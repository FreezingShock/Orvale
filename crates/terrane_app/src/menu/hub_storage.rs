//! The Hearthbook's Storage page body. This file belongs to the inventory thread: it draws the bag and storage
//! here, under the page's header and banner, which `hub.rs` keeps drawing.
use super::Menu;
use egui::{Rect, Ui};
use orvale::gameplay::profile::Profile;

/// Draw Storage's body inside `area` (below the banner, to the bottom of the sheet). Return true when it drew
/// something, so the page skips its default slot grid; false shows the default grid.
pub fn body(_ui: &mut Ui, _area: Rect, _menu: &mut Menu, _profile: &Profile) -> bool {
    false
}
