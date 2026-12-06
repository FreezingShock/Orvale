//! The game's menus, drawn with egui over the world: the title screen, the pause menu, the options
//! (Graphics and Controls), the seed prompt, and a gallery of every control state for captures.
//! The app acts on what `show` returns: it owns the world, the window and the settings file.
mod gallery;
mod hub;
mod hub_storage;
mod morph;
mod options;
mod pause;
mod title;
mod versions;

pub use terrane_app::menu::liquid::wanted_by_env;
pub use terrane_app::menu::look::apply as apply_look;

use egui::Context;
use orvale_core::settings::Settings;
use terrane_app::menu::{liquid, look, plate, widgets};
use terrane_ui::glass::Panel;
use terrane_ui::motion::{self, Tween};

/// Which screen of the menus is showing.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Page {
    /// The first screen on start-up.
    #[default]
    Title,
    /// Esc in the world.
    Pause,
    Options,
    Seed,
    /// The time-of-day picker and the season picker, opened from the pause chips.
    Time,
    Season,
    /// One Versions card: the release at this index in `orvale_core::changelog` (0 is the newest). Opened from the
    /// version plate on the title screen.
    Release(usize),
    /// Every control in every state, in two captures. Reached only through capture presets.
    Gallery,
    GallerySliders,
    /// The Hearthbook hub (M in the world).
    Hub,
    /// One Hearthbook page.
    HubPage(orvale_core::hub::Tile),
    /// One skill's page, opened from the Skills page. `half` is 0 for levels 1 to 25 and 1 for 26 to 50.
    HubTrack(orvale_core::hub::skills::HubSkill, u8),
}

/// The tabs on the options page, stacked down its left side.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Tab {
    #[default]
    Graphics,
    Sound,
    Controls,
    Interface,
}

/// What the player asked for this frame. It is defined in the game seam (`crate::game`), not here.
pub use terrane_app::game::Act;

#[derive(Default)]
pub struct Menu {
    pub open: bool,
    pub page: Page,
    pub tab: Tab,
    /// The seed field's text while the seed page is open.
    pub seed_text: String,
    focus_seed: bool,
    /// Where Back goes from the options page.
    back: Page,
    /// Draw the menus as liquid glass instead of stone (see `liquid`). Set from the environment
    /// (`TERRANE_MENU_THEME=glass`) or by a capture preset with `+glass`.
    pub glass: bool,
    /// A capture preset with `hover` in its name holds the Options button in its hover state, so the hover pose
    /// can be seen without a pointer. The app sets it from the preset.
    pub hover_button: Option<&'static str>,
    /// The live clock for the pause chips: the time choice nearest the sky clock, and the season name. The app sets
    /// it each frame.
    pub clock: (&'static str, &'static str),
    /// The glass panels of the last frame, in draw order. Empty when the menus are closed or stone.
    pub panels: Vec<Panel>,
    /// The Controls row waiting for a new key (its index in `Settings::keys`), or None. The next key pressed
    /// becomes that action's key; Esc cancels.
    pub listening: Option<usize>,
    /// Seconds since the title screen came up. It drives the title's opening animation; the app sets it
    /// each frame (real time in the game, a fixed time in captures).
    pub intro: f32,
    /// When the title came up, for the intro clock.
    intro_since: Option<std::time::Instant>,
    /// The profile the Hearthbook shows. A fresh one until the game keeps a real profile; captures use a sample.
    pub hub_profile: orvale_core::gameplay::profile::Profile,
    /// The HUD state (bag selection), lent by the app while the menu is open, for the Storage page's bag.
    pub hub_hud: terrane_app::hud::Hud,
    /// The world clock, copied in each frame, for the Calendar page.
    pub hub_time: terrane_core::sky::WorldTime,
    /// Capture presets only: show this slot hovered with its tooltip fully open (its index in the
    /// page's grid; `hub::HEAD_ICON` is the page icon in the header).
    pub hub_tip: Option<usize>,
    /// The slide between Hearthbook pages: 0 just changed, 1 at rest. Rewound on each page change (`hub_go`).
    pub hub_slide: Tween,
    /// True once a page has changed since the hub opened. It gates the level track's pulse.
    pub hub_turned: bool,
    /// Which way the last page change went: 1 deeper, -1 back out.
    pub hub_dir: f32,
    /// The hub's open and close: 0 hidden, 1 shown. It plays backwards to close, then the game resumes.
    pub hub_open: Tween,
    /// True once the hub has been asked to close (`hub_close`).
    pub hub_leaving: bool,
    /// The Hearth Level ring's fill. It starts a moment after the hub opens.
    pub hearth_ring: Tween,
    /// Capture presets only: a fixed point in the open animation and in the page slide (0 to 1 each).
    pub hub_pose: Option<(f32, f32)>,
    /// The hub key's label ("M"), for the hint on the hub.
    pub hub_key: String,
    /// The pause-family pages (Pause, Options, Seed, Time, Season) morph into each other; see `morph`.
    pub morph: morph::Morph,
    /// When the morph last advanced, for its real-time step.
    morph_last: Option<std::time::Instant>,
    /// Capture presets only: the morph is held at the frame a capture asked for, not advanced.
    morph_frozen: bool,
    /// The progress of the page being drawn, 0 hidden to 1 shown, for its items to come in on. The pause family sets it
    /// from each page's layer before drawing the page (`pause::show`).
    pub page_reveal: f32,
    /// The options tab's reveal: 0 just changed to the tab, 1 at rest. Rewound by `set_tab`, so each tab's rows come in
    /// one after another when the tab is chosen. Start it at rest (`pose(1.0)`) wherever the menus are built.
    pub tab_reveal: Tween,
}

impl Menu {
    /// The menus at start-up: the title screen.
    pub fn title() -> Menu {
        let mut menu = Menu {
            open: true,
            page: Page::Title,
            ..Default::default()
        };
        menu.tab_reveal.pose(1.0);
        menu
    }

    /// Choose an options tab. Its rows come in again, one after another, from the start of the reveal.
    pub fn set_tab(&mut self, tab: Tab) {
        if self.tab != tab {
            self.tab = tab;
            self.tab_reveal.pose(0.0);
            self.tab_reveal.go(true);
        }
    }

    /// Open the menus on `page`.
    pub fn open(&mut self, page: Page) {
        self.open = true;
        self.back = Page::Pause;
        self.go(page);
    }

    /// Advance the title's intro clock to `now`. A capture passes a fixed time, so a shot is the same every run.
    pub fn tick_intro(&mut self, now: std::time::Instant, fixed: Option<f32>) {
        if self.open && self.page == Page::Title {
            let since = *self.intro_since.get_or_insert(now);
            self.intro = fixed.unwrap_or_else(|| now.duration_since(since).as_secs_f32());
        }
    }

    pub fn close(&mut self) {
        self.open = false;
        self.hub_leaving = false;
        self.page = Page::Pause;
        // The next open fades in from nothing, rather than resuming a page that was leaving.
        self.morph = morph::Morph::default();
        self.morph_last = None;
    }

    /// Esc inside the menus: step back a page, or close them from the pause page.
    /// Returns true when the menus closed.
    pub fn escape(&mut self) -> bool {
        match self.page {
            // The title screen stays until Play or Quit.
            Page::Title => false,
            Page::Pause | Page::Gallery | Page::GallerySliders => {
                self.close();
                true
            }
            Page::Options => {
                self.go(self.back);
                false
            }
            Page::Seed | Page::Time | Page::Season => {
                self.go(Page::Pause);
                false
            }
            Page::Release(_) => {
                self.go(Page::Title);
                false
            }
            Page::Hub => {
                self.hub_close();
                false
            }
            Page::HubPage(_) => {
                self.hub_go(Page::Hub, -1.0);
                false
            }
            Page::HubTrack(..) => {
                self.hub_go(Page::HubPage(orvale_core::hub::Tile::Skills), -1.0);
                false
            }
        }
    }

    fn go(&mut self, page: Page) {
        self.page = page;
        self.listening = None;
        if page == Page::Seed {
            self.seed_text.clear();
            self.focus_seed = true;
        }
    }

    /// Open one Hearthbook page.
    pub fn open_hub_page(&mut self, tile: orvale_core::hub::Tile) {
        self.hub_go(Page::HubPage(tile), 1.0);
    }

    /// Open the hub with its opening animation. `key` is the hub key's label for the hints.
    pub fn open_hub(&mut self, key: String) {
        self.hub_tip = None;
        self.open(Page::Hub);
        self.hub_key = key;
        self.hub_turned = false;
        // The hub's items come in as it opens: the slide starts at 0 and runs with the opening, with no sideways
        // shift (`hub_dir` 0), so the tiles rise into place rather than sliding in from a page.
        self.hub_slide.pose(0.0);
        self.hub_slide.go(true);
        self.hub_dir = 0.0;
        self.hub_leaving = false;
        self.hub_open = Tween::new(motion::BASE, motion::CLOSE);
        self.hub_open.go(true);
        self.hearth_ring = Tween::new(hub::RING_TIME, hub::RING_TIME).delayed(hub::RING_DELAY);
        self.hearth_ring.go(true);
    }

    /// Start closing the hub: it plays its closing animation, then the menus close and the game resumes.
    pub fn hub_close(&mut self) {
        if !self.hub_leaving {
            self.hub_leaving = true;
            self.hub_open.go(false);
        }
    }

    /// Move between Hearthbook pages with a slide: `dir` 1 goes deeper, -1 goes back.
    pub fn hub_go(&mut self, page: Page, dir: f32) {
        self.go(page);
        self.hub_slide.pose(0.0);
        self.hub_slide.go(true);
        self.hub_turned = true;
        self.hub_dir = dir;
    }

    /// Open the Versions cards from the title screen, newest first. Back returns to the title.
    pub fn open_versions(&mut self) {
        self.back = Page::Title;
        self.go(Page::Release(0));
    }

    /// Open the options page from `back`, which Back returns to.
    fn options(&mut self, back: Page) {
        self.back = back;
        self.go(Page::Options);
    }

    /// Bring the page morph up to the current page, then advance every motion by the real time since the last frame:
    /// the morph, the hub's open and close, its page slide and the Hearth Level ring. One clock for all of them. A page
    /// outside the pause family leaves the morph at once, so it fades back in when the family opens again.
    fn step_motion(&mut self) {
        if morphs(self.page) {
            self.morph.go(self.page);
        } else {
            self.morph.leave_all();
        }
        let now = std::time::Instant::now();
        // A long frame (a stall, a window drag) advances the motions by a quarter second at most.
        let dt = self
            .morph_last
            .replace(now)
            .map_or(0.0, |last| now.duration_since(last).as_secs_f32().min(0.25));
        if !self.morph_frozen {
            self.morph.step(dt);
        }
        self.hub_open.step(dt);
        self.hub_slide.step(dt);
        self.hearth_ring.step(dt);
        self.tab_reveal.step(dt);
    }

    /// Capture presets only: hold the morph still on `to`. With `secs`, show the change from `from` to `to`, that many
    /// seconds into it (a mid-transition frame); without, show `to` at rest.
    pub fn rehearse_morph(&mut self, from: Page, to: Page, secs: Option<f32>) {
        let mut m = morph::Morph::default();
        m.go(match secs {
            Some(_) => from,
            None => to,
        });
        for _ in 0..600 {
            m.step(1.0 / 60.0);
        }
        if let Some(secs) = secs {
            m.go(to);
            m.step(secs);
        }
        self.morph = m;
        self.morph_frozen = true;
    }
}

/// The pages that morph into each other, the pause family.
fn morphs(page: Page) -> bool {
    matches!(
        page,
        Page::Title
            | Page::Pause
            | Page::Options
            | Page::Seed
            | Page::Time
            | Page::Season
            | Page::Release(_)
    )
}

/// What a capture preset shows: the screen, the tab, and whether the menus are glass.
pub struct Preset {
    pub page: Page,
    pub tab: Tab,
    pub glass: bool,
}

/// The menu a capture preset shows, or None for the plain world. A preset name is a pose, then
/// optional parts after '+': a screen (`pause`, `options`, ...) and `glass`. For example
/// `far_view+pause+glass` shows the pause menu in glass over the far view. A bare screen name
/// (`title`, `pause_menu`) shows that screen over the start view.
pub fn preset_page(name: &str) -> Option<Preset> {
    let mut parts = name.split('+');
    let first = parts.next().unwrap_or("");
    let rest: Vec<&str> = parts.collect();
    // Glass unless the name says `stone` or the environment turned it off.
    let glass = !rest.contains(&"stone") && liquid::wanted_by_env();
    let (page, tab) = std::iter::once(first)
        .chain(rest.iter().copied())
        .find_map(screen_named)?;
    Some(Preset { page, tab, glass })
}

fn screen_named(name: &str) -> Option<(Page, Tab)> {
    match name {
        "title" => Some((Page::Title, Tab::Graphics)),
        "pause" | "pause_menu" => Some((Page::Pause, Tab::Graphics)),
        "seed" => Some((Page::Seed, Tab::Graphics)),
        "time" => Some((Page::Time, Tab::Graphics)),
        "versions" => Some((Page::Release(0), Tab::Graphics)),
        "season" => Some((Page::Season, Tab::Graphics)),
        "options" => Some((Page::Options, Tab::Graphics)),
        "options_sound" => Some((Page::Options, Tab::Sound)),
        "options_controls" | "options_keys" => Some((Page::Options, Tab::Controls)),
        "options_interface" => Some((Page::Options, Tab::Interface)),
        "gallery" => Some((Page::Gallery, Tab::Graphics)),
        "gallery_sliders" => Some((Page::GallerySliders, Tab::Graphics)),
        "hub" => Some((Page::Hub, Tab::Graphics)),
        _ => {
            let rest = name.strip_prefix("hub_")?;
            if let Some(skill) = rest.strip_prefix("track_") {
                // `hub_track_mining` is levels 1 to 25; `hub_track_mining_2` is 26 to 50.
                let (name, half) = match skill.strip_suffix("_2") {
                    Some(n) => (n, 1),
                    None => (skill, 0),
                };
                return orvale_core::hub::skills::HubSkill::from_key(name)
                    .map(|s| (Page::HubTrack(s, half), Tab::Graphics));
            }
            orvale_core::hub::Tile::from_key(rest).map(|t| (Page::HubPage(t), Tab::Graphics))
        }
    }
}

/// The slot a capture preset shows with its tooltip open: `+tip3` hovers slot 3, `+tiphead` the header icon.
pub fn preset_hub_tip(name: &str) -> Option<usize> {
    name.split('+').find_map(|p| match p.strip_prefix("tip")? {
        "head" => Some(hub::HEAD_ICON),
        n => n.parse().ok(),
    })
}

/// Draw the menu for this frame and return what the player asked for.
/// `settings` is changed in place by the sliders and switches; the app saves and applies it.
pub fn show(ctx: &Context, menu: &mut Menu, settings: &mut Settings, seed: u64) -> Vec<Act> {
    let mut acts = Vec::new();
    menu.step_motion();
    liquid::begin(ctx, menu.glass);
    match menu.page {
        Page::Title
        | Page::Pause
        | Page::Options
        | Page::Seed
        | Page::Time
        | Page::Season
        | Page::Release(_) => pause::show(ctx, menu, settings, seed, &mut acts),
        Page::Gallery => gallery::show(ctx, gallery::Part::Basics),
        Page::GallerySliders => gallery::show(ctx, gallery::Part::Sliders),
        Page::Hub | Page::HubPage(_) | Page::HubTrack(..) => {
            let mut profile = std::mem::take(&mut menu.hub_profile);
            let mut hud = std::mem::take(&mut menu.hub_hud);
            orvale_core::hub::set_now(menu.hub_time);
            let act = hub::show(ctx, menu, &mut profile, &mut hud);
            menu.hub_profile = profile;
            menu.hub_hud = hud;
            match act {
                hub::HubAct::Options => menu.options(Page::Hub),
                hub::HubAct::Resume => acts.push(Act::Resume),
                hub::HubAct::None => {}
            }
        }
    }
    menu.panels = liquid::end(ctx);
    // Keep every value inside the range the game can draw.
    *settings = settings.clone().clamped();
    acts
}

/// A fixed animation point from a capture preset: `+open40` shows the hub 40% open, `+slide30` a page 30% slid in.
pub fn preset_hub_pose(name: &str) -> Option<(f32, f32)> {
    let pct = |prefix: &str| {
        name.split('+')
            .find_map(|p| p.strip_prefix(prefix)?.parse::<f32>().ok())
            .map(|v| (v / 100.0).clamp(0.0, 1.0))
    };
    let (open, slide) = (pct("open"), pct("slide"));
    (open.is_some() || slide.is_some()).then(|| (open.unwrap_or(1.0), slide.unwrap_or(1.0)))
}

/// The menus as the window's game seam sees them: the `Game` the binary passes in until the menus move into their own
/// game crate. It is the only place the menus meet the seam's types.
pub struct Builtin {
    menu: Menu,
}

impl Builtin {
    /// The title screen opens first, except in capture mode, where the preset picks the screen. The menus are liquid
    /// glass unless TERRANE_MENU_THEME=stone asks for the stone theme.
    pub fn new() -> Builtin {
        let capture_on = std::env::var_os("TERRANE_CAPTURE").is_some();
        let mut menu = if capture_on {
            let mut m = Menu::default();
            m.tab_reveal.pose(1.0);
            m
        } else {
            Menu::title()
        };
        menu.glass = wanted_by_env();
        Builtin { menu }
    }
}

impl Default for Builtin {
    fn default() -> Self {
        Builtin::new()
    }
}

impl terrane_app::game::Game for Builtin {
    type Settings = orvale_core::settings::Settings;
    type Profile = orvale_core::gameplay::profile::Profile;

    fn menu_open(&self) -> bool {
        self.menu.open
    }

    fn title_showing(&self) -> bool {
        self.menu.open && self.menu.page == Page::Title
    }

    fn hub_showing(&self) -> bool {
        matches!(
            self.menu.page,
            Page::Hub | Page::HubPage(_) | Page::HubTrack(..)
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

    fn tick(
        &mut self,
        now: std::time::Instant,
        intro: Option<f32>,
        clock: (&'static str, &'static str),
    ) {
        self.menu.tick_intro(now, intro);
        self.menu.clock = clock;
    }

    fn set_hub_time(&mut self, time: terrane_core::sky::WorldTime) {
        self.menu.hub_time = time;
    }

    fn frame(
        &mut self,
        ctx: &egui::Context,
        io: terrane_app::game::MenuIo<'_, Self::Settings, Self::Profile>,
    ) -> Vec<Act> {
        if !io.glass_ok {
            self.menu.glass = false;
        }
        // The hub shows the player's own profile and bag, moved in for the frame and moved back after.
        if io.lend {
            self.menu.hub_profile = std::mem::take(io.profile);
            self.menu.hub_hud = std::mem::take(io.hud);
        }
        let acts = show(ctx, &mut self.menu, io.settings, io.seed);
        if io.lend {
            *io.profile = std::mem::take(&mut self.menu.hub_profile);
            *io.hud = std::mem::take(&mut self.menu.hub_hud);
        }
        acts
    }

    fn hud_buttons(
        &self,
        ctx: &egui::Context,
        shown: bool,
        keys: [&str; 3],
    ) -> Option<terrane_app::game::HudAct> {
        // The buttons sit under the menus, so they are not drawn or clicked while the menus are open.
        if !shown || self.menu.open {
            return None;
        }
        hub::hud_buttons(ctx, keys)
    }

    fn apply_look(&self, ctx: &egui::Context) {
        apply_look(ctx);
    }

    fn capture_menu(&mut self, name: &str) {
        match preset_page(name) {
            Some(preset) => {
                self.menu.open(preset.page);
                // A `hover` preset holds the Options button in its hover pose (see `Menu::hover_button`).
                self.menu.hover_button = name.split('+').any(|s| s == "hover").then_some("Options");
                self.menu.tab = preset.tab;
                self.menu.tab_reveal.pose(1.0);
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
                self.menu.hub_tip = preset_hub_tip(name);
                self.menu.hub_profile = orvale_core::hub::sample_profile();
                // A capture holds the hub still: its pose below is the whole picture.
                self.menu.hub_turned = false;
                self.menu.hub_leaving = false;
                self.menu.hub_open.pose(1.0);
                self.menu.hub_slide.pose(1.0);
                self.menu.hearth_ring.pose(1.0);
                self.menu.hub_pose = preset_hub_pose(name);
                self.menu.hub_dir = 1.0;
                self.menu.hub_key = "M".into();
            }
            None => self.menu.close(),
        }
    }
}
