pub mod help_menu;
pub mod main_menu;
pub mod menu;
pub mod options_menu;
pub mod signal_menu;

use ratatui::layout::Rect;

/// Result of a menu handling an action or mouse event.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MenuResult {
    /// No action taken.
    None,
    /// Close the menu.
    Close,
    /// Apply an action from the menu.
    ApplyAction(btop_core::Action),
}

/// Trait for popup menu rendering and interaction.
pub trait PopupMenu {
    /// Render the menu into the given area.
    fn render(&self, frame: &mut ratatui::Frame, area: Rect, theme: &crate::theme::ThemeManager);
    /// Handle a key action. Returns the result.
    fn handle_action(&mut self, action: btop_core::Action) -> MenuResult;
    /// Handle a mouse event. Returns the result.
    fn handle_mouse(&mut self, _column: u16, _row: u16) -> MenuResult {
        MenuResult::None
    }
}

/// Active menu state.
#[derive(Debug)]
pub enum MenuState {
    MainMenu(crate::menus::main_menu::MainMenu),
    OptionsMenu(crate::menus::options_menu::OptionsMenu),
    HelpMenu(crate::menus::help_menu::HelpMenu),
    SignalMenu(crate::menus::signal_menu::SignalMenu),
}

impl MenuState {
    /// Render the active menu.
    pub fn render(&self, frame: &mut ratatui::Frame, area: Rect, theme: &crate::theme::ThemeManager) {
        match self {
            MenuState::MainMenu(m) => m.render(frame, area, theme),
            MenuState::OptionsMenu(m) => m.render(frame, area, theme),
            MenuState::HelpMenu(m) => m.render(frame, area, theme),
            MenuState::SignalMenu(m) => m.render(frame, area, theme),
        }
    }

    /// Handle an action on the active menu.
    pub fn handle_action(&mut self, action: btop_core::Action) -> MenuResult {
        match self {
            MenuState::MainMenu(m) => m.handle_action(action),
            MenuState::OptionsMenu(m) => m.handle_action(action),
            MenuState::HelpMenu(m) => m.handle_action(action),
            MenuState::SignalMenu(m) => m.handle_action(action),
        }
    }

    /// Handle a mouse event on the active menu.
    pub fn handle_mouse(&mut self, column: u16, row: u16) -> MenuResult {
        match self {
            MenuState::MainMenu(m) => m.handle_mouse(column, row),
            MenuState::OptionsMenu(m) => m.handle_mouse(column, row),
            MenuState::HelpMenu(m) => m.handle_mouse(column, row),
            MenuState::SignalMenu(m) => m.handle_mouse(column, row),
        }
    }
}
