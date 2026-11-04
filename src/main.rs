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
                // Ctrl+O: connect exclusively, in hop's own pane.
                (KeyCode::Char('o'), KeyModifiers::CONTROL) => {
                    if let Some(h) = app.filtered().get(app.selected) {
                        return Ok(Some(Action::Connect(h.name.clone())));
                    }
                }
                // Enter: open in the tmux splits (or in place when not inside tmux).
                (KeyCode::Enter, _) => {
                    if let Some(h) = app.filtered().get(app.selected) {
                        let name = h.name.clone();
                        if let Some(a) = open(&name, bin) {
                            return Ok(Some(a));
                        }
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
                        let name = h.name.clone();
                        if let Some(a) = open(&name, bin) {
                            return Ok(Some(a));
                        }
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

/// Inside tmux, open `name` in the splits and return None; otherwise fall back to connecting in place.
fn open(name: &str, bin: &str) -> Option<Action> {
    match std::env::var("TMUX_PANE") {
        Ok(pane) if std::env::var_os("TMUX").is_some() => {
            split(&pane, bin, name);
            None
        }
        _ => Some(Action::Connect(name.into())),
    }
}

struct Pane {
    id: String,
    left: u32,
    top: u32,
    height: u32,
}

fn list_panes() -> Vec<Pane> {
    let out = Command::new("tmux").args(["list-panes", "-F", "#{pane_id} #{pane_left} #{pane_top} #{pane_height}"]).output();
    let text = out.map(|o| String::from_utf8_lossy(&o.stdout).into_owned()).unwrap_or_default();
    text.lines()
        .filter_map(|l| {
            let mut f = l.split(' ');
            Some(Pane { id: f.next()?.into(), left: f.next()?.parse().ok()?, top: f.next()?.parse().ok()?, height: f.next()?.parse().ok()? })
        })
        .collect()
}

/// Open `ssh name` to the right of hop. The first connection takes 70% of hop's pane (leaving hop
/// at ~30%); later ones stack below the last ssh pane, then the column is evened out.
fn split(pane: &str, bin: &str, name: &str) {
    let tmux = |args: &[&str]| Command::new("tmux").args(args).output();
    let panes = list_panes();
    let hop_left = panes.iter().find(|p| p.id == pane).map_or(0, |p| p.left);
    let Some(col_left) = panes.iter().filter(|p| p.left > hop_left).map(|p| p.left).min() else {
        let _ = tmux(&["split-window", "-h", "-l", "70%", "-t", pane, "--", bin, name]);
        return;
    };
    let Some(last) = panes.iter().filter(|p| p.left == col_left).max_by_key(|p| p.top) else { return };
    let _ = tmux(&["split-window", "-v", "-t", &last.id, "--", bin, name]);

    // Equalise heights in the ssh column (n panes plus n-1 borders).
    let mut col: Vec<Pane> = list_panes().into_iter().filter(|p| p.left == col_left).collect();
    col.sort_by_key(|p| p.top);
    let n = col.len() as u32;
    let usable = col.iter().map(|p| p.height).sum::<u32>();
    let (each, extra) = (usable / n, usable % n);
    for (i, p) in col.iter().enumerate().take(col.len().saturating_sub(1)) {
        let h = each + u32::from((i as u32) < extra);
        let _ = tmux(&["resize-pane", "-t", &p.id, "-y", &h.to_string()]);
    }
}
