use ratatui::{
    layout::Rect,
    text::{Line, Span},
    widgets::{Block, Borders, Clear, List, ListItem, ListState},
    Frame,
};

use btop_core::input::Action;

use super::{MenuResult, PopupMenu};
use crate::menus::menu::centered_rect;
use crate::theme::ThemeManager;

const OPTION_ITEMS: &[&str] = &[
    "Color theme",
    "Graph symbol",
    "Update interval",
    "Show CPU",
    "Show Memory",
    "Show Network",
    "Show Process",
    "Show Disk",
    "Show Battery",
    "Show GPU",
];

/// The options menu popup.
#[derive(Debug)]
pub struct OptionsMenu {
    selected: usize,
    items: Vec<String>,
}

impl OptionsMenu {
    pub fn new() -> Self {
        Self {
            selected: 0,
            items: OPTION_ITEMS.iter().map(|s| s.to_string()).collect(),
        }
    }
}

impl Default for OptionsMenu {
    fn default() -> Self {
        Self::new()
    }
}

impl PopupMenu for OptionsMenu {
    fn render(&self, frame: &mut Frame, area: Rect, theme: &ThemeManager) {
        let width = 40u16.min(area.width);
        let height = (self.items.len() as u16 + 2).min(area.height);
        let popup_area = centered_rect(width, height, area);

        frame.render_widget(Clear, popup_area);

        let items: Vec<ListItem> = self
            .items
            .iter()
            .enumerate()
            .map(|(i, item)| {
                let style = if i == self.selected {
                    theme.style("selected")
                } else {
                    theme.style("main")
                };
                ListItem::new(Line::from(Span::styled(format!("  {}  ", item), style)))
            })
            .collect();

        let list = List::new(items)
            .block(
                Block::default()
                    .borders(Borders::ALL)
                    .title(" Options ")
                    .border_style(theme.style("border"))
                    .title_style(theme.style("title")),
            )
            .style(theme.style("main"));

        let mut state = ListState::default();
        state.select(Some(self.selected));
        frame.render_stateful_widget(list, popup_area, &mut state);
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
                if self.selected < self.items.len() - 1 {
                    self.selected += 1;
                }
                MenuResult::None
            }
            Action::Escape => MenuResult::Close,
            _ => MenuResult::None,
        }
    }
}
