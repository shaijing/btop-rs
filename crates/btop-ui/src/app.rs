use std::sync::{Arc, RwLock};
use std::time::Duration;

use crossterm::event::{self, Event, MouseEvent, MouseEventKind};
use tracing;

use btop_core::{BtopError, Config, SystemSnapshot};
use btop_core::input::Action;
use btop_input::map_event_to_action;

use crate::draw;
use crate::menus::{MenuResult, MenuState};
use crate::menus::main_menu::MainMenu;
use crate::menus::options_menu::OptionsMenu;
use crate::menus::help_menu::HelpMenu;
use crate::menus::signal_menu::SignalMenu;
use crate::theme::ThemeManager;

/// The main TUI application.
pub struct App {
    config: Config,
    theme: ThemeManager,
    snapshot: Arc<RwLock<SystemSnapshot>>,
    should_quit: bool,
    active_menu: Option<MenuState>,
    proc_scroll: usize,
}

impl App {
    /// Create a new App instance.
    fn new(config: Config, snapshot: Arc<RwLock<SystemSnapshot>>) -> Self {
        let tty_mode = config.force_tty;
        let low_color = !config.truecolor;
        let theme = ThemeManager::load(&config.color_theme, tty_mode, low_color, &config);

        Self {
            config,
            theme,
            snapshot,
            should_quit: false,
            active_menu: None,
            proc_scroll: 0,
        }
    }

    /// Run the TUI application.
    pub fn run(config: Config, snapshot: Arc<RwLock<SystemSnapshot>>) -> Result<(), BtopError> {
        // Initialize terminal
        ratatui::init();

        let result = (|| {
            let mut app = App::new(config, snapshot);
            let mut terminal = ratatui::try_init().map_err(BtopError::Terminal)?;

            // Main loop
            loop {
                if app.should_quit {
                    break;
                }

                // Render
                let snapshot_guard = app.snapshot.read().unwrap_or_else(|e| e.into_inner());
                terminal.draw(|f| {
                    draw::render(f, &snapshot_guard, &app.config, &app.theme, &app.active_menu, app.proc_scroll);
                }).map_err(BtopError::Terminal)?;
                drop(snapshot_guard);

                // Poll for events (50ms timeout)
                if event::poll(Duration::from_millis(50)).map_err(BtopError::Terminal)? {
                    let ev = event::read().map_err(BtopError::Terminal)?;
                    app.handle_event(ev);
                }
            }

            Ok(())
        })();

        // Restore terminal
        ratatui::restore();

        result
    }

    /// Handle a crossterm event.
    fn handle_event(&mut self, ev: Event) {
        match ev {
            Event::Key(key) => {
                if let Some(action) = map_event_to_action(&key, self.config.vim_keys) {
                    self.handle_action(action);
                }
            }
            Event::Mouse(mouse) => {
                self.handle_mouse(mouse);
            }
            Event::Resize(_width, _height) => {
                // Terminal resize is handled automatically by ratatui on next draw
                tracing::debug!("Terminal resized");
            }
            _ => {}
        }
    }

    /// Handle a mouse event.
    fn handle_mouse(&mut self, mouse: MouseEvent) {
        if let Some(menu) = &mut self.active_menu {
            match mouse.kind {
                MouseEventKind::ScrollUp => {
                    self.handle_action(Action::Up);
                }
                MouseEventKind::ScrollDown => {
                    self.handle_action(Action::Down);
                }
                MouseEventKind::Down(_button) => {
                    let result = menu.handle_mouse(mouse.column, mouse.row);
                    self.handle_menu_result(result);
                }
                _ => {}
            }
        }
    }

    /// Handle an action.
    fn handle_action(&mut self, action: Action) {
        // If a menu is active, delegate to it first
        if let Some(menu) = &mut self.active_menu {
            let result = menu.handle_action(action);
            self.handle_menu_result(result);
            return;
        }

        // No menu active — handle global actions
        match action {
            Action::Quit => {
                self.should_quit = true;
            }
            Action::MainMenu => {
                self.active_menu = Some(MenuState::MainMenu(MainMenu::new()));
            }
            Action::OptionsMenu => {
                self.active_menu = Some(MenuState::OptionsMenu(OptionsMenu::new()));
            }
            Action::Help | Action::F1 => {
                self.active_menu = Some(MenuState::HelpMenu(HelpMenu::new()));
            }
            Action::SignalMenu | Action::Kill => {
                self.active_menu = Some(MenuState::SignalMenu(SignalMenu::new()));
            }
            Action::Escape => {
                // Nothing to close
            }
            Action::Up => {
                if self.proc_scroll > 0 {
                    self.proc_scroll -= 1;
                }
            }
            Action::Down => {
                let snapshot = self.snapshot.read().unwrap_or_else(|e| e.into_inner());
                let max = snapshot.processes.len().saturating_sub(1);
                if self.proc_scroll < max {
                    self.proc_scroll += 1;
                }
            }
            Action::PageUp => {
                self.proc_scroll = self.proc_scroll.saturating_sub(10);
            }
            Action::PageDown => {
                let snapshot = self.snapshot.read().unwrap_or_else(|e| e.into_inner());
                let max = snapshot.processes.len().saturating_sub(1);
                self.proc_scroll = (self.proc_scroll + 10).min(max);
            }
            Action::Home => {
                self.proc_scroll = 0;
            }
            Action::End => {
                let snapshot = self.snapshot.read().unwrap_or_else(|e| e.into_inner());
                let max = snapshot.processes.len().saturating_sub(1);
                self.proc_scroll = max;
            }
            _ => {
                tracing::debug!("Unhandled action: {:?}", action);
            }
        }
    }

    /// Handle the result of a menu action.
    fn handle_menu_result(&mut self, result: MenuResult) {
        match result {
            MenuResult::None => {}
            MenuResult::Close => {
                self.active_menu = None;
            }
            MenuResult::ApplyAction(action) => {
                self.active_menu = None;
                // Re-handle the action without a menu active
                self.handle_action(action);
            }
        }
    }
}
