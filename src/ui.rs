use crate::App;
use ratatui::{
    Frame,
    layout::{Constraint, Layout, Position, Rect},
    style::{Color, Modifier, Style, Stylize},
    text::{Line, Span},
    widgets::{Block, BorderType, Paragraph},
};

const ACCENT: Color = Color::Cyan;
const DIM: Color = Color::DarkGray;

const ENTRY_STRIDE: usize = 2; // One host line followed by one blank line.

fn visible_entries(area: Rect) -> usize {
    usize::from(area.height).div_ceil(ENTRY_STRIDE)
}

pub fn clicked_entry(area: Rect, scroll: usize, col: u16, row: u16) -> Option<usize> {
    if !area.contains(Position::new(col, row)) {
        return None;
    }
    let offset = usize::from(row - area.y);
    offset.is_multiple_of(ENTRY_STRIDE).then_some(scroll + offset / ENTRY_STRIDE)
}

pub fn draw(f: &mut Frame, app: &mut App, searching: bool) {
    let [title, search, list, status] =
        Layout::vertical([Constraint::Length(1), Constraint::Length(3), Constraint::Min(3), Constraint::Length(1)]).areas(f.area());

    f.render_widget(Paragraph::new("shp - SSH session manager").centered().bold(), title);

    let block = Block::bordered().border_type(BorderType::Rounded).border_style(Style::new().fg(ACCENT)).title(" Search ");
    let inner = block.inner(search);
    f.render_widget(Paragraph::new(app.query.value()).block(block), search);
    if searching { f.set_cursor_position((inner.x + app.query.visual_cursor() as u16, inner.y)); }

    let hosts = app.filtered();
    let n = hosts.len();
    let sel = app.selected.min(n.saturating_sub(1));
    let frame = Block::bordered().border_type(BorderType::Rounded).border_style(Style::new().fg(DIM)).title(format!(" Hosts ({n}) "));
    let area = frame.inner(list);
    let h = visible_entries(area);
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
        .flat_map(|(i, host)| {
            let style = if i == sel { Style::new().add_modifier(Modifier::REVERSED) } else { Style::new() };
            [Line::from(vec![
                Span::styled(format!(" {:<w$.w$}", host.name, w = col.saturating_sub(1)), style.bold()),
                Span::styled(host.target(), if i == sel { style } else { Style::new().fg(DIM) }),
            ]), Line::default()]
        })
        .collect();
    let body: Paragraph = if n == 0 {
        Paragraph::new("\n  No matching hosts in ~/.ssh/config").style(Style::new().fg(DIM))
    } else {
        Paragraph::new(lines)
    };
    f.render_widget(body.block(frame), list);
    app.scroll = scroll;
    app.list_area = area;
    app.selected = sel;

    f.render_widget(
        Paragraph::new("type to search · ↑/↓ select · Enter connect · left click open options · right click edit/add · Esc quit").style(Style::new().fg(DIM)),
        status,
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn spaced_rows_fit_and_only_host_rows_are_clickable() {
        let area = Rect::new(1, 5, 20, 3);
        assert_eq!(visible_entries(area), 2);
        assert_eq!(visible_entries(Rect::new(1, 5, 20, 2)), 1);
        assert_eq!(clicked_entry(area, 4, 1, 5), Some(4));
        assert_eq!(clicked_entry(area, 4, 1, 6), None);
        assert_eq!(clicked_entry(area, 4, 1, 7), Some(5));
        assert_eq!(clicked_entry(area, 4, 1, 9), None);
        assert_eq!(clicked_entry(area, 4, 0, 5), None);
    }
}
