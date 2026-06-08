use ratatui::{
    layout::Rect,
    text::{Line, Span},
    widgets::{Block, Borders, Clear, List, ListItem},
    Frame,
};

use btop_core::input::Action;

use super::{MenuResult, PopupMenu};
use crate::menus::menu::centered_rect;
use crate::theme::ThemeManager;

const HELP_LINES: &[&str] = &[
    "btop-rs - System Monitor",
    "",
    "Keys:",
    "  q / Ctrl+c  - Quit",
    "  Esc         - Close menu / Cancel",
    "  m           - Main menu",
    "  o           - Options menu",
    "  h / ?       - Help",
    "  /           - Search processes",
    "  f           - Filter processes",
    "  t           - Toggle tree view",
    "  r           - Reverse sort",
    "  n           - Sort by name",
    "  u           - Sort by user",
    "  1-7         - Toggle boxes",
    "  Up/Down     - Navigate",
    "  Enter       - Select / Confirm",
    "",
    "Press Esc to close",
];

/// The help menu popup.
#[derive(Debug)]
pub struct HelpMenu {
    selected: usize,
    lines: Vec<String>,
}

impl HelpMenu {
    pub fn new() -> Self {
        Self {
            selected: 0,
            lines: HELP_LINES.iter().map(|s| s.to_string()).collect(),
        }
    }
}

impl Default for HelpMenu {
    fn default() -> Self {
        Self::new()
    }
}

impl PopupMenu for HelpMenu {
    fn render(&self, frame: &mut Frame, area: Rect, theme: &ThemeManager) {
        let width = 50u16.min(area.width);
        let height = (self.lines.len() as u16 + 2).min(area.height);
        let popup_area = centered_rect(width, height, area);

        frame.render_widget(Clear, popup_area);

        let items: Vec<ListItem> = self
            .lines
            .iter()
            .enumerate()
            .map(|(i, line)| {
                let style = if i == 0 {
                    theme.style("title")
                } else if line.starts_with("  ") {
                    theme.style("main")
                } else if !line.is_empty() {
                    theme.style("hi_fg")
                } else {
                    theme.style("main")
                };
                ListItem::new(Line::from(Span::styled(line.clone(), style)))
            })
            .collect();

        let list = List::new(items)
            .block(
                Block::default()
                    .borders(Borders::ALL)
                    .title(" Help ")
                    .border_style(theme.style("border"))
                    .title_style(theme.style("title")),
            )
            .style(theme.style("main"));

        frame.render_widget(list, popup_area);
    }

    fn handle_action(&mut self, action: Action) -> MenuResult {
        match action {
            Action::Up => {
                if self.selected > 0 {
                    self.selected -= 1;
                }
                MenuResult::None
            }
            Action::Down => {
                if self.selected < self.lines.len() - 1 {
                    self.selected += 1;
                }
                MenuResult::None
            }
            Action::Escape => MenuResult::Close,
            _ => MenuResult::None,
        }
    }
}
