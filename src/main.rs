mod hosts;
mod ui;

use anyhow::Result;
use hosts::Host;
use ratatui::crossterm::{
    event::{self, DisableMouseCapture, EnableMouseCapture, Event, KeyCode, KeyEventKind, KeyModifiers, MouseButton, MouseEventKind},
    execute,
};
use std::{io::stdout, process::Command};
use tui_input::{Input, backend::crossterm::EventHandler};

pub struct App {
    pub hosts: Vec<Host>,
    pub query: Input,
    pub selected: usize,
    pub list_top: u16, // screen row of first list item, set by ui
    pub scroll: usize,
    pub quit: bool,
}

impl App {
    pub fn filtered(&self) -> Vec<&Host> {
        let q = self.query.value().to_lowercase();
        self.hosts
            .iter()
            .filter(|h| q.split_whitespace().all(|w| h.name.to_lowercase().contains(w) || h.hostname.to_lowercase().contains(w)))
            .collect()
    }
}

fn main() -> Result<()> {
    let path = std::env::var_os("HOP_CONFIG").map(Into::into).unwrap_or_else(hosts::default_path);
    let mut app = App { hosts: hosts::load(&path), query: Input::default(), selected: 0, list_top: 0, scroll: 0, quit: false };
    let bin = std::env::var("HOP_SSH").unwrap_or_else(|_| "ssh".into());
    while !app.quit {
        let mut terminal = ratatui::init();
        execute!(stdout(), EnableMouseCapture)?;
        let picked = run(&mut terminal, &mut app, &bin);
        execute!(stdout(), DisableMouseCapture)?;
        ratatui::restore();
        match picked? {
            // Run ssh in the foreground; when it exits we come back to the list.
            Some(Action::Connect(name)) => {
                if let Err(e) = Command::new(&bin).arg(&name).status() {
                    eprintln!("hop: failed to run {bin}: {e}");
                }
            }
            // Jump to the last matching Host line in the file that defines it.
            Some(Action::Edit(host)) => {
                let status = Command::new("nvim")
                    .arg("+normal! G")
                    .arg(format!("+?{}?", hosts::vim_pattern(&host.name)))
                    .arg(&host.file)
                    .status();
                if let Err(e) = status {
                    eprintln!("hop: failed to run nvim: {e}");
                }
                app.hosts = hosts::load(&path);
            }
            None => {}
        }
    }
    Ok(())
}

enum Action {
    Connect(String),
    Edit(Host),
}

fn run(term: &mut ratatui::DefaultTerminal, app: &mut App, bin: &str) -> Result<Option<Action>> {
    loop {
        term.draw(|f| ui::draw(f, app))?;
        let ev = event::read()?;
        let n = app.filtered().len();
        match ev {
            Event::Key(k) if k.kind != KeyEventKind::Release => match (k.code, k.modifiers) {
                (KeyCode::Esc, _) | (KeyCode::Char('c' | 'q'), KeyModifiers::CONTROL) => {
                    app.quit = true;
                    return Ok(None);
                }
                (KeyCode::Char('e'), KeyModifiers::CONTROL) => {
                    if let Some(h) = app.filtered().get(app.selected) {
                        return Ok(Some(Action::Edit((*h).clone())));
                    }
                }
                (KeyCode::Char('o'), KeyModifiers::CONTROL) => {
                    if let Some(h) = app.filtered().get(app.selected) {
                        let name = h.name.clone();
                        // Inside tmux: open to the right and keep hop as a side bar. Otherwise connect in place.
                        match std::env::var("TMUX_PANE") {
                            Ok(pane) if std::env::var_os("TMUX").is_some() => split(&pane, bin, &name),
                            _ => return Ok(Some(Action::Connect(name))),
                        }
                    }
                }
                (KeyCode::Enter, _) => {
                    if let Some(h) = app.filtered().get(app.selected) {
                        return Ok(Some(Action::Connect(h.name.clone())));
                    }
                }
                (KeyCode::Down, _) | (KeyCode::Char('n'), KeyModifiers::CONTROL) => app.selected = (app.selected + 1).min(n.saturating_sub(1)),
                (KeyCode::Up, _) | (KeyCode::Char('p'), KeyModifiers::CONTROL) => app.selected = app.selected.saturating_sub(1),
                (KeyCode::PageDown, _) => app.selected = (app.selected + 10).min(n.saturating_sub(1)),
                (KeyCode::PageUp, _) => app.selected = app.selected.saturating_sub(10),
                _ => {
                    app.query.handle_event(&Event::Key(k));
                    app.selected = 0;
                }
            },
            Event::Mouse(m) => match m.kind {
                MouseEventKind::Down(MouseButton::Left) if m.row >= app.list_top => {
                    let i = app.scroll + (m.row - app.list_top) as usize;
                    if let Some(h) = app.filtered().get(i) {
                        return Ok(Some(Action::Connect(h.name.clone())));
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

/// Open `ssh name` to the right of hop. The first connection takes 70% of hop's pane (leaving hop
/// at ~30%); later ones split the rightmost existing pane, so hop keeps its width.
fn split(pane: &str, bin: &str, name: &str) {
    let tmux = |args: &[&str]| Command::new("tmux").args(args).output();
    let listing = tmux(&["list-panes", "-F", "#{pane_left} #{pane_id}"])
        .map(|o| String::from_utf8_lossy(&o.stdout).into_owned())
        .unwrap_or_default();
    let panes: Vec<(u32, &str)> = listing.lines().filter_map(|l| l.split_once(' ')).filter_map(|(x, id)| Some((x.parse().ok()?, id))).collect();
    let hop_left = panes.iter().find(|p| p.1 == pane).map_or(0, |p| p.0);
    let rightmost = panes.iter().filter(|p| p.0 > hop_left).max_by_key(|p| p.0);
    let _ = match rightmost {
        Some((_, id)) => tmux(&["split-window", "-h", "-t", id, "--", bin, name]),
        None => tmux(&["split-window", "-h", "-l", "70%", "-t", pane, "--", bin, name]),
    };
}
