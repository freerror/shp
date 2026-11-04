use crate::App;
use ratatui::{
    Frame,
    layout::{Constraint, Layout},
    style::{Color, Modifier, Style, Stylize},
    text::{Line, Span},
    widgets::{Block, BorderType, Paragraph},
};

const ACCENT: Color = Color::Cyan;
const DIM: Color = Color::DarkGray;

pub fn draw(f: &mut Frame, app: &mut App) {
    let [title, search, list, status] =
        Layout::vertical([Constraint::Length(1), Constraint::Length(3), Constraint::Min(3), Constraint::Length(1)]).areas(f.area());

    f.render_widget(Paragraph::new("hop - SSH session manager").centered().bold(), title);

    let block = Block::bordered().border_type(BorderType::Rounded).border_style(Style::new().fg(ACCENT)).title(" Search ");
    let inner = block.inner(search);
    f.render_widget(Paragraph::new(app.query.value()).block(block), search);
    f.set_cursor_position((inner.x + app.query.visual_cursor() as u16, inner.y));

    let hosts = app.filtered();
    let n = hosts.len();
    let sel = app.selected.min(n.saturating_sub(1));
    let h = list.height.saturating_sub(2) as usize;
    // Keep the selection in view.
    let mut scroll = app.scroll;
    if sel < scroll {
        scroll = sel;
    } else if h > 0 && sel >= scroll + h {
        scroll = sel + 1 - h;
    }
    let col = (list.width.saturating_sub(2) / 2) as usize;
    let lines: Vec<Line> = hosts
        .iter()
        .enumerate()
        .skip(scroll)
        .take(h)
        .map(|(i, host)| {
            let style = if i == sel { Style::new().add_modifier(Modifier::REVERSED) } else { Style::new() };
            Line::from(vec![
                Span::styled(format!(" {:<w$.w$}", host.name, w = col.saturating_sub(1)), style.bold()),
                Span::styled(host.target(), if i == sel { style } else { Style::new().fg(DIM) }),
            ])
        })
        .collect();
    let body: Paragraph = if n == 0 {
        Paragraph::new("\n  No matching hosts in ~/.ssh/config").style(Style::new().fg(DIM))
    } else {
        Paragraph::new(lines)
    };
    f.render_widget(
        body.block(Block::bordered().border_type(BorderType::Rounded).border_style(Style::new().fg(DIM)).title(format!(" Hosts ({n}) "))),
        list,
    );
    app.scroll = scroll;
    app.list_top = list.y + 1;
    app.selected = sel;

    f.render_widget(
        Paragraph::new("type to search · ↑/↓ select · Enter/click open in split · ^O connect here · ^E edit · Esc quit").style(Style::new().fg(DIM)),
        status,
    );
}
