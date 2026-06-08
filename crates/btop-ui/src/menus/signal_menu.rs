use ratatui::{
    layout::Rect,
    text::{Line, Span},
    widgets::{Block, Borders, Clear, List, ListItem, ListState},
    Frame,
};

use btop_core::input::Action;
use btop_core::signal::Signal;

use super::{MenuResult, PopupMenu};
use crate::menus::menu::centered_rect;
use crate::theme::ThemeManager;

/// Signal menu entry.
#[derive(Debug)]
struct SignalEntry {
    name: String,
    signal: Signal,
}

const SIGNAL_ITEMS: &[(&str, Signal)] = &[
    ("SIGHUP  (1)", Signal::Hup),
    ("SIGINT  (2)", Signal::Int),
    ("SIGQUIT (3)", Signal::Quit),
    ("SIGKILL (9)", Signal::Kill),
    ("SIGTERM (15)", Signal::Term),
    ("SIGUSR1 (10)", Signal::Usr1),
    ("SIGUSR2 (12)", Signal::Usr2),
    ("SIGSTOP (19)", Signal::Stop),
    ("SIGCONT (18)", Signal::Cont),
];

/// The signal menu popup for sending signals to processes.
#[derive(Debug)]
pub struct SignalMenu {
    selected: usize,
    items: Vec<SignalEntry>,
}

impl SignalMenu {
    pub fn new() -> Self {
        Self {
            selected: 0,
            items: SIGNAL_ITEMS
                .iter()
                .map(|(name, sig)| SignalEntry {
                    name: name.to_string(),
                    signal: *sig,
                })
                .collect(),
        }
    }

    /// Get the currently selected signal.
    pub fn selected_signal(&self) -> Option<Signal> {
        self.items.get(self.selected).map(|e| e.signal)
    }
}

impl Default for SignalMenu {
    fn default() -> Self {
        Self::new()
    }
}

impl PopupMenu for SignalMenu {
    fn render(&self, frame: &mut Frame, area: Rect, theme: &ThemeManager) {
        let width = 30u16.min(area.width);
        let height = (self.items.len() as u16 + 2).min(area.height);
        let popup_area = centered_rect(width, height, area);

        frame.render_widget(Clear, popup_area);

        let items: Vec<ListItem> = self
            .items
            .iter()
            .enumerate()
            .map(|(i, entry)| {
                let style = if i == self.selected {
                    theme.style("selected")
                } else {
                    theme.style("main")
                };
                ListItem::new(Line::from(Span::styled(format!("  {}  ", entry.name), style)))
            })
            .collect();

        let list = List::new(items)
            .block(
                Block::default()
                    .borders(Borders::ALL)
                    .title(" Send Signal ")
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
            Action::Enter => {
                // Signal sending is handled by the app layer
                MenuResult::Close
            }
            Action::Escape => MenuResult::Close,
            _ => MenuResult::None,
        }
    }
}
