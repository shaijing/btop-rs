pub mod keybinds;
pub mod keyboard;
pub mod mouse;

pub use keybinds::Keybinds;
pub use keyboard::map_event_to_action;
pub use mouse::{detect_region, UiRegion};