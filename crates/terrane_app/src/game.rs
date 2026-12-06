//! The seam between the window and the game. The window owns the world, the GPU and the settings file; the game
//! owns what is drawn over the world (the menus, the hub button) and what the player asks for in them. The binary
//! passes a `Game` to `app::start_from_args`, so a game crate can supply its own.
//!
//! This file names no game: the game's settings and profile types come in as associated types, and the adapter
//! that wraps the current menus lives in `menu`.
use std::time::Instant;

use crate::hud::Hud;
use egui::Context;
use terrane_core::sky::WorldTime;
use terrane_ui::glass::Panel;

/// What the player asked for in the menus this frame. The window acts on it: it owns the world, the window and the
/// settings file. Setting changes are not here: the game writes them into the settings it was lent, and the window
/// notices the difference.
#[derive(Clone, Debug, PartialEq)]
pub enum Act {
    /// Close the menus and take the mouse (Play on the title, Resume in the pause menu).
    Resume,
    /// Use the typed text as the seed (blank means random).
    UseSeed(String),
    RandomSeed,
    /// Set the world clock to this hour of the day (the time picker).
    SetTime(f64),
    /// Set the season, by index 0 to 3 (Spring to Winter), keeping the day within it (the season picker).
    SetSeason(u32),
    /// Save the world now, and keep playing (Back to Title saves, then the menu goes to the title).
    Save,
    /// Leave the game. The world is saved on the way out.
    Quit,
}

/// A press on one of the HUD's bottom-right buttons: the hub, the Pack, or the pause menu.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HudAct {
    Hub,
    Pack,
    Pause,
}

/// What the window lends the game for one frame of its menus.
pub struct MenuIo<'a, Settings, Profile> {
    /// The world's seed, for the seed page and the hub.
    pub seed: u64,
    pub settings: &'a mut Settings,
    /// Whether the GPU can draw liquid glass. Without it the menus fall back to stone.
    pub glass_ok: bool,
    /// Lend the player's own profile and bag to the hub for this frame. Captures keep their sample profile.
    pub lend: bool,
    pub profile: &'a mut Profile,
    pub hud: &'a mut Hud,
}

/// Everything the window asks of the game. The window calls these at fixed points of its frame (see
/// docs/engine/APP_STRUCTURE.md); the game keeps its own state behind them.
pub trait Game {
    /// The game's settings, as the window keeps them.
    type Settings;
    /// The player's profile, as the window keeps it.
    type Profile: Default;
    /// Whether the menus are open. While they are, the world ignores play keys and the mouse.
    fn menu_open(&self) -> bool;
    /// Whether the title screen is the open page.
    fn title_showing(&self) -> bool;
    /// Whether the hub, or one of its pages, is the open page.
    fn hub_showing(&self) -> bool;
    /// Open the hub. `key` is the label of the hub key, for the hints.
    fn open_hub(&mut self, key: String);
    /// Start closing the hub (its key pressed again, or Back on its first page).
    fn hub_close(&mut self);
    /// Open the pause menu (Esc in the world).
    fn open_pause(&mut self);
    /// Open the seed prompt (F7 in the world).
    fn open_seed(&mut self);
    /// Esc inside the menus. Returns true when the menus closed, so the window takes the mouse back.
    fn escape(&mut self) -> bool;
    /// Close the menus at once.
    fn close(&mut self);
    /// The Controls row waiting for a new key, or None.
    fn listening(&self) -> Option<usize>;
    /// Set or clear the Controls row waiting for a new key.
    fn set_listening(&mut self, row: Option<usize>);
    /// The glass panels of the last open menu frame, in draw order. Empty when the menus are closed or stone.
    fn panels(&self) -> &[Panel];
    /// The title's clock and the pause chips' clock, for this frame. Called only while the menus are open.
    /// `intro` is a fixed time in captures, or None for real time.
    fn tick(&mut self, now: Instant, intro: Option<f32>, clock: (&'static str, &'static str));
    /// The world clock, for the hub's calendar page. Called every frame.
    fn set_hub_time(&mut self, time: WorldTime);
    /// Draw the open menus into the frame's egui pass, and return what the player asked for.
    fn frame(&mut self, ctx: &Context, io: MenuIo<'_, Self::Settings, Self::Profile>) -> Vec<Act>;
    /// Draw the HUD's bottom-right buttons (hub, Pack, pause), each with its key label, and return the one clicked
    /// this frame. `shown` is false while the HUD is hidden. `keys` are the hub, Pack and pause key labels.
    fn hud_buttons(&self, ctx: &Context, shown: bool, keys: [&str; 3]) -> Option<HudAct>;
    /// Set the menus' look once the egui context exists.
    fn apply_look(&self, ctx: &Context);
    /// Capture presets only: show the menu page a preset name asks for, or close the menus when it asks for none.
    fn capture_menu(&mut self, name: &str);
}
