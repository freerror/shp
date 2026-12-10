mod hosts;
mod prompt;
mod grid;
use grid::split;
mod ui;

use anyhow::Result;
use hosts::Host;
use ratatui::crossterm::{
    event::{self, DisableMouseCapture, EnableMouseCapture, Event, KeyCode, KeyEventKind, KeyModifiers, MouseButton, MouseEventKind},
    execute,
};
use std::{io::stdout, process::Command};
use tui_input::{Input, backend::crossterm::EventHandler};

#[derive(Default)]
pub struct App {
    pub query: Input,
    pub selected: usize,
    pub list_area: ratatui::layout::Rect, // list interior, set by ui
    pub scroll: usize,
}

fn main() -> Result<()> {
    let path = std::env::var_os("SHP_CONFIG").map(Into::into).unwrap_or_else(hosts::default_path);
    let mut hosts = hosts::load(&path);
    let mut app = App::default();
    let bin = std::env::var("SHP_SSH").unwrap_or_else(|_| "ssh".into());
    loop {
        let mut terminal = ratatui::init();
        execute!(stdout(), EnableMouseCapture)?;
        let picked = run(&mut terminal, &mut app, &hosts, &bin);
        execute!(stdout(), DisableMouseCapture)?;
        ratatui::restore();
        match picked? {
            // Run ssh in the foreground; when it exits we come back to the list.
            Some(Action::Connect(name)) => {
                if let Err(e) = Command::new(&bin).arg("--").arg(&name).status() {
                    eprintln!("shp: failed to run {bin}: {e}");
                }
            }
            Some(Action::RemoteTmux(name)) => {
                if let Err(e) = Command::new(&bin).args(remote_tmux_args(&name)).status() {
                    eprintln!("shp: failed to run {bin}: {e}");
                }
            }
            // Pass only a numeric line number to the editor, never config text as a command.
            Some(Action::Edit(host)) => {
                let status = Command::new("nvim")
                    .arg(format!("+{}", host.line))
                    .arg("--")
                    .arg(&host.file)
                    .status();
                if let Err(e) = status {
                    eprintln!("shp: failed to run nvim: {e}");
                }
                hosts = hosts::load(&path);
            }
            Some(Action::Add) => {
                if let Err(e) = Command::new("nvim").arg("--").arg(&path).status() {
                    eprintln!("shp: failed to run nvim: {e}");
                }
                hosts = hosts::load(&path);
            }
            None => break,
        }
    }
    Ok(())
}

fn remote_tmux_args(host: &str) -> [&str; 4] {
    ["-t", "--", host, "tmux a"]
}

enum Action {
    Connect(String),
    RemoteTmux(String),
    Edit(Host),
    Add,
}

fn run(term: &mut ratatui::DefaultTerminal, app: &mut App, hosts: &[Host], bin: &str) -> Result<Option<Action>> {
    use prompt::{Choice, Prompt};
    let mut prompt: Option<Prompt> = None;
    let mut help = false;
    let mut matches = hosts::filtered(hosts, app.query.value());
    let cell_width = std::env::var("SHP_CELL_WIDTH").ok().and_then(|s| s.parse::<u16>().ok());
    loop {
        term.draw(|f| {
            let (area, show_target) = ui::content_layout(f.area(), cell_width);
            ui::draw(f, area, app, &matches, prompt.is_none() && !help, show_target);
            if help { ui::draw_help(f, area); }
            else if let Some(menu) = &mut prompt { menu.draw(f, area); }
        })?;
        // Mouse capture reports motion even though the picker has no hover or drag actions.
        let ev = loop {
            match event::read()? {
                Event::Mouse(m) if matches!(m.kind, MouseEventKind::Moved | MouseEventKind::Drag(_) | MouseEventKind::Up(_)) => continue,
                ev => break ev,
            }
        };
        if matches!(&ev, Event::Key(k) if k.code == KeyCode::F(1) && k.kind == KeyEventKind::Press) {
            help = !help;
            continue;
        }
        if help {
            if matches!(&ev, Event::Key(k) if k.code == KeyCode::Esc && k.kind == KeyEventKind::Press) {
                help = false;
            }
            continue;
        }
        let selected = matches.get(app.selected).copied();
        if let Some(menu) = &mut prompt {
            match menu.handle(ev) {
                prompt::Response::Choose(choice) => {
                    prompt = None;
                    match (choice, selected) {
                        (Choice::Dedicated, Some(h)) => return Ok(Some(Action::Connect(h.name.clone()))),
                        (Choice::Tmux, Some(h)) => {
                            if let Some(pane) = tmux_pane() { split(&pane, bin, &["--", &h.name]); }
                        }
                        (Choice::SplitRemoteTmux, Some(h)) => {
                            if let Some(pane) = tmux_pane() { split(&pane, bin, &remote_tmux_args(&h.name)); }
                        }
                        (Choice::RemoteTmux, Some(h)) => return Ok(Some(Action::RemoteTmux(h.name.clone()))),
                        (Choice::Edit, Some(h)) => return Ok(Some(Action::Edit(h.clone()))),
                        (Choice::Add, _) => return Ok(Some(Action::Add)),
                        _ => {}
                    }
                }
                prompt::Response::Dismiss => prompt = None,
                prompt::Response::Stay => {}
            }
            continue;
        }
        let n = matches.len();
        match ev {
            Event::Key(k) if k.kind != KeyEventKind::Release => match (k.code, k.modifiers) {
                (KeyCode::Esc, _) | (KeyCode::Char('c' | 'q'), KeyModifiers::CONTROL) => return Ok(None),
                (KeyCode::Char('e'), KeyModifiers::CONTROL) => {
                    let Some(h) = selected else { continue };
                    return Ok(Some(Action::Edit(h.clone())));
                }
                // Ctrl+O: connect exclusively, in shp's own pane.
                (KeyCode::Char('o'), KeyModifiers::CONTROL) => {
                    let Some(h) = selected else { continue };
                    return Ok(Some(Action::Connect(h.name.clone())));
                }
                // Enter: open in the tmux splits (or in place when not inside tmux).
                (KeyCode::Enter, _) => {
                    let Some(h) = selected else { continue };
                    if let Some(pane) = tmux_pane() {
                        split(&pane, bin, &["--", &h.name]);
                    } else {
                        return Ok(Some(Action::Connect(h.name.clone())));
                    }
                }
                (KeyCode::Down, _) | (KeyCode::Char('n'), KeyModifiers::CONTROL) => app.selected = (app.selected + 1).min(n.saturating_sub(1)),
                (KeyCode::Up, _) | (KeyCode::Char('p'), KeyModifiers::CONTROL) => app.selected = app.selected.saturating_sub(1),
                (KeyCode::PageDown, _) => app.selected = (app.selected + 10).min(n.saturating_sub(1)),
                (KeyCode::PageUp, _) => app.selected = app.selected.saturating_sub(10),
                _ => {
                    if app.query.handle_event(&Event::Key(k)).is_some_and(|change| change.value) {
                        matches = hosts::filtered(hosts, app.query.value());
                        app.selected = 0;
                    }
                }
            },
            Event::Mouse(m) => match m.kind {
                MouseEventKind::Down(button @ (MouseButton::Left | MouseButton::Right)) => {
                    let hit = ui::clicked_entry(app.list_area, app.scroll, m.column, m.row).filter(|&i| i < n);
                    if let Some(i) = hit { app.selected = i; }
                    if app.list_area.contains((m.column, m.row).into()) {
                        prompt = Prompt::for_click(button, (m.column, m.row).into(), hit.is_some(), tmux_pane().is_some());
                    }
                }
                MouseEventKind::ScrollDown => app.selected = (app.selected + 1).min(n.saturating_sub(1)),
                MouseEventKind::ScrollUp => app.selected = app.selected.saturating_sub(1),
                _ => {}
            },
            _ => {}
        }
    }
}

fn tmux_pane() -> Option<String> {
    std::env::var_os("TMUX")?;
    std::env::var("TMUX_PANE").ok()
}
