//! The seam between the window and the game. The window owns the world, the GPU and the settings file; the game
//! owns what is drawn over the world (the menus, the Hearthbook button) and what the player asks for in them. The
//! binary passes a `Game` to `app::start_from_args`, so a game crate can supply its own. `Builtin` is the menus as
//! they are today, still inside this crate. Step (c) of the engine/game split moves the menus into `orvale_game`.
use std::time::Instant;

use egui::Context;
use orvale::{gameplay::profile::Profile, settings::Settings};
use terrane_core::sky::WorldTime;
use terrane_ui::glass::Panel;

use crate::{
    hud::Hud,
    menu::{self, Menu, Page},
};

/// What the player asked for in the menus this frame. The window acts on it: it owns the world, the window and the
/// settings file. Setting changes are not here: the game writes them into the `Settings` it was lent, and the window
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

/// What the window lends the game for one frame of its menus.
pub struct MenuIo<'a> {
    /// The world's seed, for the seed page and the Hearthbook.
    pub seed: u64,
    pub settings: &'a mut Settings,
    /// Whether the GPU can draw liquid glass. Without it the menus fall back to stone.
    pub glass_ok: bool,
    /// Lend the player's own profile and bag to the Hearthbook for this frame. Captures keep their sample profile.
    pub lend: bool,
    pub profile: &'a mut Profile,
    pub hud: &'a mut Hud,
}

/// Everything the window asks of the game. The window calls these at fixed points of its frame (see
/// docs/engine/APP_STRUCTURE.md); the game keeps its own state behind them.
pub trait Game {
    /// Whether the menus are open. While they are, the world ignores play keys and the mouse.
    fn menu_open(&self) -> bool;
    /// Whether the title screen is the open page.
    fn title_showing(&self) -> bool;
    /// Whether the Hearthbook, or one of its pages, is the open page.
    fn hub_showing(&self) -> bool;
    /// Open the Hearthbook. `key` is the label of the hub key, for the hints.
    fn open_hub(&mut self, key: String);
    /// Start closing the Hearthbook (its key pressed again, or Back on its first page).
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
    /// The world clock, for the Hearthbook's Calendar page. Called every frame.
    fn set_hub_time(&mut self, time: WorldTime);
    /// Draw the open menus into the frame's egui pass, and return what the player asked for.
    fn frame(&mut self, ctx: &Context, io: MenuIo<'_>) -> Vec<Act>;
    /// Draw the Hearthbook button on the HUD, with its key. Drawn while the menus are closed.
    fn hub_button(&self, ctx: &Context, key: &str);
    /// Set the menus' look once the egui context exists.
    fn apply_look(&self, ctx: &Context);
    /// Capture presets only: show the menu page a preset name asks for, or close the menus when it asks for none.
    fn capture_menu(&mut self, name: &str);
}

/// The menus as they are in this crate, for the game this binary runs until step (c) moves them out.
pub struct Builtin {
    menu: Menu,
}

impl Builtin {
    /// The title screen opens first, except in capture mode, where the preset picks the screen. The menus are liquid
    /// glass unless TERRANE_MENU_THEME=stone asks for the stone theme.
    pub fn new() -> Builtin {
        let capture_on = std::env::var_os("TERRANE_CAPTURE").is_some();
        let mut menu = if capture_on {
            Menu::default()
        } else {
            Menu::title()
        };
        menu.glass = menu::wanted_by_env();
        Builtin { menu }
    }
}

impl Default for Builtin {
    fn default() -> Self {
        Builtin::new()
    }
}

impl Game for Builtin {
    fn menu_open(&self) -> bool {
        self.menu.open
    }

    fn title_showing(&self) -> bool {
        self.menu.open && self.menu.page == Page::Title
    }

    fn hub_showing(&self) -> bool {
        matches!(
            self.menu.page,
            Page::Hub | Page::HubPage(_) | Page::HubTrack(_)
        )
    }

    fn open_hub(&mut self, key: String) {
        self.menu.open_hub(key);
    }

    fn hub_close(&mut self) {
        self.menu.hub_close();
    }

    fn open_pause(&mut self) {
        self.menu.open(Page::Pause);
    }

    fn open_seed(&mut self) {
        self.menu.open(Page::Seed);
    }

    fn escape(&mut self) -> bool {
        self.menu.escape()
    }

    fn close(&mut self) {
        self.menu.close();
    }

    fn listening(&self) -> Option<usize> {
        self.menu.listening
    }

    fn set_listening(&mut self, row: Option<usize>) {
        self.menu.listening = row;
    }

    fn panels(&self) -> &[Panel] {
        &self.menu.panels
    }

    fn tick(&mut self, now: Instant, intro: Option<f32>, clock: (&'static str, &'static str)) {
        self.menu.tick_intro(now, intro);
        self.menu.clock = clock;
    }

    fn set_hub_time(&mut self, time: WorldTime) {
        self.menu.hub_time = time;
    }

    fn frame(&mut self, ctx: &Context, io: MenuIo<'_>) -> Vec<Act> {
        if !io.glass_ok {
            self.menu.glass = false;
        }
        // The Hearthbook shows the player's own profile and bag, moved in for the frame and moved back after.
        if io.lend {
            self.menu.hub_profile = std::mem::take(io.profile);
            self.menu.hub_hud = std::mem::take(io.hud);
        }
        let acts = menu::show(ctx, &mut self.menu, io.settings, io.seed);
        if io.lend {
            *io.profile = std::mem::take(&mut self.menu.hub_profile);
            *io.hud = std::mem::take(&mut self.menu.hub_hud);
        }
        acts
    }

    fn hub_button(&self, ctx: &Context, key: &str) {
        menu::hub_button(ctx, key);
    }

    fn apply_look(&self, ctx: &Context) {
        menu::apply_look(ctx);
    }

    fn capture_menu(&mut self, name: &str) {
        match menu::preset_page(name) {
            Some(preset) => {
                self.menu.open(preset.page);
                // A `hover` preset holds the Options button in its hover pose (see `Menu::hover_button`).
                self.menu.hover_button = name.split('+').any(|s| s == "hover").then_some("Options");
                self.menu.tab = preset.tab;
                self.menu.glass = preset.glass;
                // The morph is held still in a capture: at rest, or at TERRANE_MORPH_AT seconds into a change
                // from TERRANE_MORPH_FROM (`title` or `pause`, default pause).
                let secs = std::env::var("TERRANE_MORPH_AT")
                    .ok()
                    .and_then(|v| v.trim().parse::<f32>().ok());
                let from = match std::env::var("TERRANE_MORPH_FROM").ok().as_deref() {
                    Some("title") => Page::Title,
                    _ => Page::Pause,
                };
                self.menu.rehearse_morph(from, preset.page, secs);
                self.menu.hub_tip = menu::preset_hub_tip(name);
                self.menu.hub_profile = orvale::hub::sample_profile();
                self.menu.hub_since = None;
                self.menu.hub_opened = None;
                self.menu.hub_pose = menu::preset_hub_pose(name);
                self.menu.hub_dir = 1.0;
                self.menu.hub_key = "M".into();
            }
            None => self.menu.close(),
        }
    }
}
