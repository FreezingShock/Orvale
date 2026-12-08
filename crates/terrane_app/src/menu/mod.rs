//! The drawing that the window's own UI shares with the game's menus: liquid glass, the stone look, the plate and
//! the widgets. The menus themselves are in the game crate.
pub mod liquid;
pub mod look;
pub mod plate;
pub mod scroll;
pub mod sprite;
pub mod tooltip;
pub mod widgets;

pub use liquid::wanted_by_env;
pub use look::apply as apply_look;
