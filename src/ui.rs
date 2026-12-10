use crate::App;
use ratatui::{
    Frame,
    layout::{Constraint, Layout, Position, Rect},
    style::{Color, Style, Stylize},
    text::Line,
    widgets::{Block, BorderType, Borders, Clear, Padding, Paragraph},
};

const ACCENT: Color = Color::Cyan;
pub(crate) const HEADING: Color = Color::Magenta;
const TARGET: Color = Color::Green;

pub(crate) fn selection_style() -> Style {
    Style::new().fg(Color::Yellow).bold().reversed()
}

const BUTTON_HEIGHT: u16 = 3;

fn button_height(area: Rect) -> u16 {
    if area.height < BUTTON_HEIGHT { 1 } else { BUTTON_HEIGHT }
}

fn visible_entries(area: Rect) -> usize {
    usize::from(area.height / button_height(area))
}

pub fn clicked_entry(area: Rect, scroll: usize, col: u16, row: u16) -> Option<usize> {
    if !area.contains(Position::new(col, row)) {
        return None;
    }
    let index = usize::from((row - area.y) / button_height(area));
    (index < visible_entries(area)).then_some(scroll + index)
}

pub fn content_area(screen: Rect, metrics: Option<(u16, u16)>, fallback: Option<u16>) -> Rect {
    // Some terminals report no pixel size. Estimate an 8 px cell in that case.
    let (columns, pixels) = metrics.filter(|&(c, p)| c > 0 && p >= c)
        .unwrap_or((1, fallback.filter(|&px| px > 0).unwrap_or(8)));
    let cap = 700 * u32::from(columns) / u32::from(pixels);
    let width = u32::from(screen.width).min(cap) as u16;
    Rect::new(screen.x + (screen.width - width) / 2, screen.y, width, screen.height)
}

pub fn draw(f: &mut Frame, area: Rect, app: &mut App, searching: bool) {
    let [search, list, status] =
        Layout::vertical([Constraint::Length(3), Constraint::Min(3), Constraint::Length(1)]).areas(area);

    let block = Block::bordered().border_type(BorderType::Rounded).border_style(Style::new().fg(ACCENT)).title(" Search ");
    let inner = block.inner(search);
    f.render_widget(Paragraph::new(app.query.value()).fg(ACCENT).block(block), search);
    if searching { f.set_cursor_position((inner.x + app.query.visual_cursor() as u16, inner.y)); }

    let hosts = app.filtered();
    let n = hosts.len();
    let sel = app.selected.min(n.saturating_sub(1));
    let frame = Block::bordered().border_type(BorderType::Rounded).border_style(Style::new().fg(TARGET)).title(format!(" Hosts ({n}) "));
    let area = frame.inner(list);
    let h = visible_entries(area);
    // Keep the selection in view.
    let mut scroll = app.scroll;
    if sel < scroll {
        scroll = sel;
    } else if h > 0 && sel >= scroll + h {
        scroll = sel + 1 - h;
    }
    f.render_widget(frame, list);
    if n == 0 {
        f.render_widget(Paragraph::new("\n  No matching hosts in ~/.ssh/config").yellow(), area);
    }
    let height = button_height(area);
    for (row, host) in hosts.iter().skip(scroll).take(h).enumerate() {
        let bounds = Rect::new(area.x, area.y + row as u16 * height, area.width, height);
        let selected = scroll + row == sel;
        let borders = if height == BUTTON_HEIGHT { Borders::ALL } else { Borders::LEFT | Borders::RIGHT };
        let button = Block::default().borders(borders).border_type(BorderType::Rounded)
            .border_style(if selected { Color::Yellow } else { ACCENT })
            .padding(Padding::horizontal(1));
        let [alias, target] = Layout::horizontal([Constraint::Ratio(1, 2); 2]).areas(button.inner(bounds));
        f.render_widget(button, bounds);
        f.render_widget(Paragraph::new(host.name.as_str()).style(if selected { selection_style() } else { Style::new().fg(ACCENT).bold() }), alias);
        f.render_widget(Paragraph::new(host.target()).style(if selected { selection_style() } else { Style::new().fg(TARGET) }), target);
    }
    app.scroll = scroll;
    app.list_area = area;
    app.selected = sel;

    f.render_widget(
        Paragraph::new(Line::from(vec![
            "shp ssh picker".fg(HEADING), " · ".into(), "F1 help".fg(ACCENT),
        ])),
        status,
    );
}

pub fn draw_help(f: &mut Frame, screen: Rect) {
    let lines = [
        "Type to filter hosts", "↑ / ↓       Select host", "Enter       Connect", "Ctrl-O      Connect here",
        "Ctrl-E      Edit host", "Left click  Open options", "Right click Edit or add", "Esc         Quit picker",
    ];
    let width = screen.width.min(32);
    let height = screen.height.min(lines.len() as u16 + 2);
    let area = Rect::new(screen.x + (screen.width - width) / 2, screen.y + (screen.height - height) / 2, width, height);
    let block = Block::bordered().border_type(BorderType::Rounded).border_style(HEADING)
        .title(" Help ").title_bottom(" Esc or F1 to close ");
    f.render_widget(Clear, area);
    f.render_widget(Paragraph::new(lines.join("\n")).block(block), area);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn content_is_centered_and_capped_to_whole_cells() {
        let screen = Rect::new(2, 3, 120, 24);
        assert_eq!(content_area(screen, Some((120, 1200)), None), Rect::new(27, 3, 70, 24));
        assert_eq!(content_area(screen, Some((120, 600)), Some(12)), screen);
        for metrics in [None, Some((120, 0))] {
            assert_eq!(content_area(screen, metrics, None), Rect::new(18, 3, 87, 24));
            assert_eq!(content_area(screen, metrics, Some(10)), Rect::new(27, 3, 70, 24));
        }
    }

    #[test]
    fn buttons_are_clickable_edge_to_edge_but_not_in_unused_space() {
        let area = Rect::new(1, 5, 20, 7);
        assert_eq!(visible_entries(area), 2);
        assert_eq!(visible_entries(Rect::new(1, 5, 20, 1)), 1);
        for row in 5..8 {
            assert_eq!(clicked_entry(area, 4, 1, row), Some(4));
            assert_eq!(clicked_entry(area, 4, 20, row + 3), Some(5));
        }
        assert_eq!(clicked_entry(area, 4, 1, 11), None);
        assert_eq!(clicked_entry(area, 4, 0, 5), None);
    }
}
