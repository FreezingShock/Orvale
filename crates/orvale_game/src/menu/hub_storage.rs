//! The Hearthbook's Storage page body: the player's real bag and hotbar, drawn with the HUD's own bag grid
//! (`hud::pack::bag_grid`), centred under the page's banner. Clicking a cell selects it and binds it to the selected
//! hotbar key, a right click equips it, as in the Pack.
use super::hub::Profile;
use egui::{Context, Pos2, Rect, Ui};
use terrane_app::hud::{pack, Hud};

/// The bag grid's size: nine across, three bag rows and the hotbar row, 56 pt cells with 6 pt gaps.
pub const BAG_W: f32 = 9.0 * 56.0 + 8.0 * 6.0;
pub const BAG_H: f32 = 4.0 * 56.0 + 3.0 * 6.0;

/// Draw the bag centred at the top of `area`. Returns the bag slot under the pointer, for the tooltip.
pub fn body(ui: &mut Ui, area: Rect, hud: &mut Hud, profile: &mut Profile) -> Option<usize> {
    let origin = Pos2::new(area.center().x - BAG_W / 2.0, area.top());
    pack::bag_grid(ui, origin, hud, profile)
}

/// The bag's tooltip for the hovered slot.
pub fn tooltip(ctx: &Context, profile: &Profile, slot: Option<usize>) {
    pack::bag_tooltip(ctx, profile, slot);
}
