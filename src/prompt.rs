use crate::ui::{HEADING, selection_style};
use ratatui::{
    Frame,
    crossterm::event::{Event, KeyCode, KeyEventKind, MouseButton, MouseEventKind},
    layout::{Position, Rect},
    style::Stylize,
    text::Line,
    widgets::{Block, Clear, Paragraph},
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Choice {
    Dedicated,
    Tmux,
    RemoteTmux,
    Edit,
    Add,
}

impl Choice {
    fn label(self) -> &'static str {
        match self {
            Self::Dedicated => "Open",
            Self::Tmux => "Split right",
            Self::RemoteTmux => "Open remote tmux",
            Self::Edit => "Edit",
            Self::Add => "Add new",
        }
    }
}

pub enum Response {
    Stay,
    Dismiss,
    Choose(Choice),
}

pub struct Prompt {
    choices: &'static [Choice],
    selected: usize,
    anchor: Position,
    rows: Rect,
}

impl Prompt {
    pub fn for_click(button: MouseButton, anchor: Position, host: bool, tmux: bool) -> Option<Self> {
        use Choice::*;
        let choices: &'static [Choice] = match (button, host, tmux) {
            (MouseButton::Left, true, true) => &[Dedicated, Tmux, RemoteTmux],
            (MouseButton::Left, true, false) => &[Dedicated, RemoteTmux],
            (MouseButton::Right, true, _) => &[Edit, Add],
            (MouseButton::Right, false, _) => &[Add],
            _ => return None,
        };
        Some(Self {
            choices,
            selected: 0,
            anchor,
            rows: Rect::default(),
        })
    }

    fn bounds(&self, screen: Rect) -> Rect {
        let width = screen.width.min(22);
        let height = screen.height.min(self.choices.len() as u16 + 2);
        Rect::new(
            self.anchor.x.clamp(screen.x, screen.right() - width),
            self.anchor.y.clamp(screen.y, screen.bottom() - height),
            width,
            height,
        )
    }

    pub fn draw(&mut self, f: &mut Frame, content: Rect) {
        let area = self.bounds(content);
        let block = Block::bordered().border_style(HEADING).title(" Actions ".fg(HEADING).bold());
        self.rows = block.inner(area);
        let lines: Vec<_> = self
            .choices
            .iter()
            .enumerate()
            .map(|(i, choice)| {
                let line = Line::from(choice.label());
                if i == self.selected {
                    line.style(selection_style())
                } else {
                    line
                }
            })
            .collect();
        f.render_widget(Clear, area);
        f.render_widget(Paragraph::new(lines).block(block), area);
    }

    pub fn handle(&mut self, event: Event) -> Response {
        match event {
            Event::Key(k) if k.kind != KeyEventKind::Release => match k.code {
                KeyCode::Esc => return Response::Dismiss,
                KeyCode::Enter => return Response::Choose(self.choices[self.selected]),
                KeyCode::Up => self.selected = self.selected.saturating_sub(1),
                KeyCode::Down => self.selected = (self.selected + 1).min(self.choices.len() - 1),
                _ => {}
            },
            Event::Mouse(m) if m.kind == MouseEventKind::Down(MouseButton::Left) => {
                if self.rows.contains((m.column, m.row).into()) {
                    return Response::Choose(self.choices[usize::from(m.row - self.rows.y)]);
                }
                return Response::Dismiss;
            }
            _ => {}
        }
        Response::Stay
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ratatui::crossterm::event::{KeyModifiers, MouseEvent};

    #[test]
    fn menu_choices_depend_on_target_and_tmux() {
        use Choice::*;
        use MouseButton::*;
        let pos = Position::new(10, 5);
        assert_eq!(
            Prompt::for_click(Left, pos, true, true).unwrap().choices,
            &[Dedicated, Tmux, RemoteTmux]
        );
        assert_eq!(
            Prompt::for_click(Left, pos, true, false).unwrap().choices,
            &[Dedicated, RemoteTmux]
        );
        assert!(Prompt::for_click(Left, pos, false, true).is_none());
        assert_eq!(
            Prompt::for_click(Right, pos, true, false).unwrap().choices,
            &[Edit, Add]
        );
        assert_eq!(
            Prompt::for_click(Right, pos, false, false).unwrap().choices,
            &[Add]
        );
    }

    #[test]
    fn menu_stays_at_click_or_moves_just_enough_to_fit() {
        let pos = Position::new(30, 15);
        let menu = Prompt::for_click(MouseButton::Left, pos, true, true).unwrap();
        assert_eq!(menu.bounds(Rect::new(2, 3, 80, 24)), Rect::new(30, 15, 22, 5));
        assert_eq!(menu.bounds(Rect::new(2, 3, 40, 14)), Rect::new(20, 12, 22, 5));
        assert_eq!(menu.bounds(Rect::new(2, 3, 10, 2)), Rect::new(2, 3, 10, 2));
    }

    #[test]
    fn clicking_second_option_chooses_it_and_clicking_outside_dismisses() {
        let mut menu = Prompt::for_click(MouseButton::Right, Position::new(1, 1), true, false).unwrap();
        menu.rows = Rect::new(2, 2, 10, 2);
        let click = |row| {
            Event::Mouse(MouseEvent {
                kind: MouseEventKind::Down(MouseButton::Left),
                column: 3,
                row,
                modifiers: KeyModifiers::NONE,
            })
        };
        assert!(matches!(
            menu.handle(click(3)),
            Response::Choose(Choice::Add)
        ));
        assert!(matches!(menu.handle(click(4)), Response::Dismiss));
    }
}
