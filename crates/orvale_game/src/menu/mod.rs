//! The game's menus, drawn with egui over the world: the title screen, the pause menu, the options
//! (Graphics and Controls), the seed prompt, and a gallery of every control state for captures.
//! The app acts on what `show` returns: it owns the world, the window and the settings file.
mod banner;
mod book;
mod brand;
mod container;
mod creative;
mod credits;
mod gallery;
mod icons;
mod morph;
mod options;
mod pause;
pub mod recipe_hits;
pub mod search;
mod sky_glyphs;
mod sky_rows;
mod splash;
mod station;
mod title;
mod trade;
mod versions;
mod worlds;

pub use terrane_app::menu::liquid::wanted_by_env;
pub use terrane_app::menu::look::apply as apply_look;

use egui::Context;
use orvale_core::settings::Settings;
use orvale_core::theme;
use terrane_app::menu::{liquid, look, plate, widgets};
use terrane_ui::glass::Panel;
use terrane_ui::motion::Tween;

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
    /// The Updates screen: every milestone and its patch tags. Opened from the title's Updates button or the version
    /// plate in the bottom left.
    Updates,
    /// The Credits screen: the makers, the engine and the font licences. Opened from the title's credits icon or pause.
    Credits,
    /// The saved worlds, from the title's Play, and the screen that makes a new one.
    Worlds,
    NewWorld,
    /// Every control in every state, in two captures. Reached only through capture presets.
    Gallery,
    GallerySliders,
}

/// The tabs on the options page, stacked down its left side.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Tab {
    #[default]
    Graphics,
    Performance,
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
    /// The world list and the New World form.
    pub worlds: worlds::State,
    focus_seed: bool,
    /// Where Back goes from the options page.
    back: Page,
    /// Draw the menus as liquid glass instead of stone (see `liquid`). Set from the environment
    /// (`TERRANE_MENU_THEME=glass`) or by a capture preset with `+glass`.
    pub glass: bool,
    /// A capture preset with `hover` in its name holds the Options button in its hover state, so the hover pose
    /// can be seen without a pointer. The app sets it from the preset.
    pub hover_button: Option<&'static str>,
    /// The live sky for the pause menu's picker. The app sets it each frame.
    pub sky: terrane_app::game::SkyNow,
    /// How far the blur has lifted off the world for the sky picker, 0 to 1, where it is heading, and when a sky was
    /// last picked (egui time).
    pub sky_peek: f32,
    pub sky_peek_to: f32,
    pub sky_picked: Option<f64>,
    /// The glass panels of the last frame, in draw order. Empty when the menus are closed or stone.
    pub panels: Vec<Panel>,
    /// The Controls row waiting for a new key (its index in `Settings::keys`), or None. The next key pressed
    /// becomes that action's key; Esc cancels.
    pub listening: Option<usize>,
    /// The Controls tab's search text: it filters the binds by name, bind or section.
    pub bind_query: String,
    /// The options search: one bar for every setting, with room for other menus to add hits.
    pub search: search::Search,
    /// The row the search just jumped to (its label and the time it was reached, NaN until drawn); it glows briefly.
    pub focus: Option<(String, f64)>,
    /// A search hit that belongs to another menu (a recipe, a Hearthbook page): the menu that owns it takes it from here.
    pub pending_jump: Option<search::Hit>,
    /// Options was opened from the Hearthbook: Back and Esc go back to the Hearthbook, not to the pause page.
    pub from_book: bool,
    /// Set when Options leaves to the Hearthbook; the frame turns it into `Act::OpenBook`.
    want_book: bool,
    /// Seconds since the title screen came up. It drives the title's opening animation; the app sets it
    /// each frame (real time in the game, a fixed time in captures).
    pub intro: f32,
    /// When the title came up, for the intro clock.
    intro_since: Option<std::time::Instant>,
    /// The pause-family pages (Pause, Options, Seed) morph into each other; see `morph`.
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

    /// True while the title's panorama should keep its camera, blur and rotation: the title itself, and the Options
    /// and Updates screens opened from it. Opening those must not move the background.
    pub fn on_title_backdrop(&self) -> bool {
        self.open
            && (self.page == Page::Title
                || (self.back == Page::Title
                    && matches!(self.page, Page::Options | Page::Updates | Page::Credits))
                || matches!(self.page, Page::Worlds | Page::NewWorld))
    }

    pub fn close(&mut self) {
        self.open = false;
        // The glass panels of the last frame go with the menus; a screen drawn after them (the character select)
        // must not sit on a ghost of the page that closed.
        self.panels.clear();
        self.page = Page::Pause;
        // A bind waiting for a key must not outlive the menu: the next key press would be taken as that bind.
        self.listening = None;
        // The next open fades in from nothing, rather than resuming a page that was leaving.
        self.morph = morph::Morph::default();
        self.morph_last = None;
        self.from_book = false;
        (self.sky_peek, self.sky_peek_to, self.sky_picked) = (0.0, 0.0, None);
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
                // Esc clears the search first, then leaves.
                if self.search.active() {
                    self.search.clear();
                } else if self.from_book {
                    // The next menu frame turns this into `Act::OpenBook`, which closes the menus and opens the book.
                    self.want_book = true;
                } else {
                    self.go(self.back);
                }
                false
            }
            Page::Seed => {
                self.go(Page::Pause);
                false
            }
            Page::Updates => {
                self.go(self.back);
                false
            }
            Page::Credits => {
                self.go(self.back);
                false
            }
            Page::Worlds => {
                self.go(Page::Title);
                false
            }
            Page::NewWorld => {
                self.go(Page::Worlds);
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

    /// Open the Updates screen from the title screen. Back returns to the title.
    pub fn open_versions(&mut self) {
        self.open_updates(Page::Title);
    }

    /// Open the Updates screen from `back`, which Back returns to.
    pub fn open_updates(&mut self, back: Page) {
        self.back = back;
        self.go(Page::Updates);
    }

    /// Open the Credits screen from `back`, which Back returns to.
    pub fn open_credits(&mut self, back: Page) {
        self.back = back;
        self.go(Page::Credits);
    }

    /// Open the options page from `back`, which Back returns to.
    fn options(&mut self, back: Page) {
        self.back = back;
        self.go(Page::Options);
    }

    /// Bring the page morph up to the current page, then advance every motion by the real time since the last frame:
    /// the morph and the options tab. One clock for both. A page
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
            | Page::Updates
            | Page::Credits
            | Page::Worlds
            | Page::NewWorld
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
/// The Orvale look of every scrollbar: a sharp well, and a bevelled thumb that lights on hover.
pub fn scroll_look() -> terrane_app::menu::scroll::BarLook {
    let mix = |a: [u8; 3], b: [u8; 3], t: f32| {
        std::array::from_fn(|i| (a[i] as f32 + (b[i] as f32 - a[i] as f32) * t).round() as u8)
    };
    terrane_app::menu::scroll::BarLook {
        well: mix(theme::SHADE, theme::NIGHT, 0.5),
        rule: theme::RULE,
        thumb: theme::STROKE,
        lit: theme::PANEL_HI,
        glow: theme::GLOW,
        hover_ms: theme::MOTION_HOVER_MS,
        press_ms: theme::MOTION_PRESS_MS,
    }
}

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
        "worlds" => Some((Page::Worlds, Tab::Graphics)),
        "new_world" => Some((Page::NewWorld, Tab::Graphics)),
        "credits" => Some((Page::Credits, Tab::Graphics)),
        "versions" | "updates" => Some((Page::Updates, Tab::Graphics)),
        "options" => Some((Page::Options, Tab::Graphics)),
        "options_performance" | "options_perf" => Some((Page::Options, Tab::Performance)),
        "options_sound" => Some((Page::Options, Tab::Sound)),
        "options_controls" | "options_keys" => Some((Page::Options, Tab::Controls)),
        "options_interface" => Some((Page::Options, Tab::Interface)),
        "gallery" => Some((Page::Gallery, Tab::Graphics)),
        "gallery_sliders" => Some((Page::GallerySliders, Tab::Graphics)),
        _ => None,
    }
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
        | Page::Updates
        | Page::Credits
        | Page::Worlds
        | Page::NewWorld => pause::show(ctx, menu, settings, seed, &mut acts),
        Page::Gallery => gallery::show(ctx, gallery::Part::Basics),
        Page::GallerySliders => gallery::show(ctx, gallery::Part::Sliders),
    }
    menu.panels = liquid::end(ctx);
    // Keep every value inside the range the game can draw.
    *settings = settings.clone().clamped();
    acts
}

/// The menus as the window's game seam sees them: the `Game` the binary passes in until the menus move into their own
/// game crate. It is the only place the menus meet the seam's types.
pub struct Builtin {
    menu: Menu,
    /// The biome entry card: the rules and the card on screen (see `biome_card.rs`).
    biome: crate::biome_card::BiomeCard,
    /// How far down the popup stack reaches this frame, so the block panel sits under it.
    popups_bottom: std::cell::Cell<f32>,
    /// The info sidebar under the minimap (see `info_side.rs`).
    info_side: crate::info_side::InfoSide,
    /// The collection unlock card (see `tier_card.rs`).
    tier: crate::tier_card::TierCard,
    /// The block info panel at the top middle (see `block_info.rs`).
    block_info: crate::block_info::BlockInfo,
    /// The Pack's book (M). The window draws the HUD through a shared reference, so the book sits in a cell.
    book: std::cell::RefCell<book::Book>,
    /// The items the options search can name, for its recipe hits.
    recipe_items: recipe_hits::Items,
    /// The character screen, while it is up (after a world is chosen, before play).
    characters: Option<crate::characters::Select>,
    /// The character being played: its profile is written to its own file on every save.
    active_character: Option<u64>,
    /// The last card text written, so an unchanged character is not rewritten.
    last_card: Option<String>,
    /// The glass of the menu that just closed, and when it closed (see `leaving_panels`).
    ghost: Option<(Vec<Panel>, std::time::Instant)>,
}

impl Builtin {
    /// The title screen opens first, except in capture mode, where the preset picks the screen. The menus are liquid
    /// glass unless TERRANE_MENU_THEME=stone asks for the stone theme.
    pub fn new() -> Builtin {
        // The item tooltips the engine HUD draws (hotbar and empty gear slots) come from this crate.
        terrane_app::hud::set_tip_source(&crate::hud_tip::ITEM_TIPS);
        terrane_app::hud::set_label_tips(&crate::hud_label_tip::LABEL_TIPS);
        let capture_on = std::env::var_os("TERRANE_CAPTURE").is_some();
        let mut menu = if capture_on {
            let mut m = Menu::default();
            m.tab_reveal.pose(1.0);
            m
        } else {
            Menu::title()
        };
        menu.glass = wanted_by_env();
        let recipe_items = recipe_hits::Items::default();
        menu.search.register(recipe_items.provider());
        // The item list is built on first use (about 40 ms, on the first frame of the character screen's starting kit),
        // so another thread builds it at start.
        std::thread::spawn(|| orvale_core::gameplay::inventory::find_giveable(""));
        Builtin {
            menu,
            biome: Default::default(),
            popups_bottom: Default::default(),
            info_side: Default::default(),
            tier: Default::default(),
            block_info: Default::default(),
            book: Default::default(),
            recipe_items,
            characters: None,
            active_character: None,
            last_card: None,
            ghost: None,
        }
    }
}

/// Seconds the glass of a closed menu takes to lift off the world. The game has the mouse and keys back at once.
const LEAVE_SECS: f32 = 0.16;

impl Builtin {
    /// Keeps the glass of the open menu to fade out after it closes. Only its scrim and its big sheet: the small pieces
    /// belong to buttons that are gone. The title and the character screen hand over with their own covers.
    fn keep_ghost(&mut self) {
        if self.menu.open && !self.menu.on_title_backdrop() && !self.menu.panels.is_empty() {
            let panels = self.menu.panels.iter().take(2).copied().collect();
            self.ghost = Some((panels, std::time::Instant::now()));
        }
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

    fn biome_sampled(&mut self, biome: terrane_core::terrain::Biome, now: f32) {
        self.biome.sampled(biome, now);
    }

    fn biome_preset(&mut self, name: &str, now: f32) {
        self.biome.preset(name, now);
    }

    fn tier_up(&mut self, key: &str, tier: u32, now: f32) {
        self.tier.tier_up(key, tier, now);
    }

    fn creature_tier_up(&mut self, creature: &str, tier: u32, now: f32) {
        if let Some(kind) = orvale_core::creatures::Kind::from_name(creature) {
            self.tier.beast_up(kind, tier, now);
        }
    }

    fn skill_level_card(&mut self, skill: usize, level: u32, now: f32) {
        self.tier.skill_up(skill, level, now);
    }

    fn profile_level_card(&mut self, level: u32, now: f32) {
        self.tier.hearth_up(level, now);
    }

    fn take_chat_lines(&mut self) -> Vec<String> {
        self.tier.take_chat()
    }

    fn tier_card_preset(&mut self, name: &str, now: f32) {
        self.tier.preset(name, now);
    }

    fn tier_card_ui(&self, ctx: &Context, now: f32, hub_key: &str, profile: &Self::Profile) {
        self.tier.ui(ctx, now, hub_key, profile);
    }

    fn tier_card_answerable(&self, now: f32) -> bool {
        self.tier.answerable(now)
    }

    fn tier_card_showing(&self, now: f32) -> bool {
        self.tier.showing(now)
    }

    fn tier_card_dismiss(&mut self, now: f32) -> bool {
        self.tier.dismiss(now)
    }

    fn book_show_collections(&self) {
        use orvale_core::hub::{collections::Cat, Tile};
        // A Bestiary card opens its creature's tiers; a collection card the Collections.
        let page = match self.tier.last_beast() {
            Some(kind) => book::BookPage::Mob(kind),
            None => book::BookPage::Category(Tile::Collections, Cat::Mining),
        };
        self.book.borrow_mut().go(page);
    }

    fn info_side_ui(
        &self,
        ctx: &Context,
        profile: &Self::Profile,
        sky: &terrane_app::game::HudFeed,
        column: egui::Rect,
        now: f32,
    ) {
        self.info_side.ui(ctx, profile, sky, column, now);
    }

    fn info_side_preset(&mut self, name: &str) {
        self.info_side.preset(name);
    }

    fn top_middle(&self, now: f32, popups_bottom: f32, covered: bool) {
        self.popups_bottom.set(popups_bottom);
        self.biome.step(
            now,
            covered || popups_bottom > 0.0 || self.tier.showing(now),
        );
    }

    fn biome_card_ui(&self, ctx: &Context, now: f32) {
        self.biome.ui(ctx, now);
    }

    fn block_aimed(
        &mut self,
        block: Option<(terrane_core::block::BlockId, &'static str)>,
        held: (terrane_core::registry::Tool, u8),
        now: f32,
    ) {
        self.block_info.aimed(block, held, now);
    }

    fn block_info_preset(&mut self, name: &str, now: f32) {
        self.block_info.preset(name, now);
    }

    fn talk_ui(&self, ctx: &Context, hud: &terrane_app::hud::Hud) {
        if let Some(t) = &hud.talk {
            crate::talk_box::show(ctx, t);
        }
    }

    fn block_info_ui(&self, ctx: &Context, now: f32) {
        let biome = self.biome.alpha(now);
        let covered = self.tier.showing(now);
        self.block_info
            .ui(ctx, now, biome, self.popups_bottom.get(), covered);
    }

    fn menu_open(&self) -> bool {
        self.menu.open || self.characters.is_some()
    }

    fn profile_saved(&mut self, profile: &Self::Profile) {
        // Skills and pack belong to the character: write them to its file, only when they changed.
        let Some(id) = self.active_character.filter(|&id| id != 0) else {
            return;
        };
        let card = format!(
            "{id}{:?}",
            orvale_core::save::characters::fingerprint(profile)
        );
        if self.last_card.as_deref() == Some(card.as_str()) {
            return;
        }
        match orvale_core::save::characters::write(terrane_app::seed::saves_dir(), id, profile) {
            Ok(()) => self.last_card = Some(card),
            Err(e) => eprintln!("character not saved: {e}"),
        }
    }

    fn scene(&self) -> Option<&terrane_app::game::Scene> {
        self.characters.as_ref().map(|c| c.scene())
    }

    fn world_chosen(&mut self, _world: &str) {
        // Characters live apart from worlds: the list is the same whichever world was chosen.
        self.menu.close();
        self.active_character = None;
        self.characters = Some(crate::characters::Select::open(
            terrane_app::seed::saves_dir(),
        ));
    }

    fn title_showing(&self) -> bool {
        self.menu.on_title_backdrop()
    }

    fn book(
        &self,
        ctx: &egui::Context,
        frame: terrane_app::game::BookFrame,
        hud: &mut terrane_app::hud::Hud,
        profile: &mut Self::Profile,
    ) -> terrane_app::game::BookAct {
        self.book.borrow_mut().draw(ctx, frame, hud, profile)
    }

    fn creative(
        &self,
        ctx: &egui::Context,
        frame: terrane_app::game::BookFrame,
        hud: &mut terrane_app::hud::Hud,
        profile: &mut Self::Profile,
    ) {
        // The creative face's well is shared with a block's menu (the anvil, the enchanting table).
        if hud.station_shown && hud.trade.is_some() {
            trade::show(ctx, frame, hud, profile);
        } else if hud.station_shown && hud.banner_at.is_some() {
            banner::show(ctx, frame, hud);
        } else if hud.station_shown && hud.container_at.is_some() {
            container::show(ctx, frame, hud, profile);
        } else if hud.station_shown {
            station::show(ctx, frame, hud, profile);
        } else {
            creative::show(ctx, frame, hud, profile);
        }
    }

    fn book_back(&self) -> bool {
        self.book.borrow_mut().back()
    }

    fn book_reset(&self) {
        self.book.borrow_mut().reset();
    }

    fn book_open_sacks(&self) {
        self.book.borrow_mut().open_sacks();
    }

    fn open_options(&mut self) {
        // From the Hearthbook: straight to Options, with no pause page flashing in first, and Back returns to the book.
        self.menu.open(Page::Options);
        self.menu.back = Page::Pause;
        self.menu.from_book = true;
    }

    fn open_pause(&mut self) {
        self.menu.open(Page::Pause);
    }

    fn open_seed(&mut self) {
        self.menu.open(Page::Seed);
    }

    fn escape(&mut self) -> bool {
        self.keep_ghost();
        let closed = self.menu.escape();
        if !closed {
            self.ghost = None;
        }
        closed
    }

    fn close(&mut self) {
        self.keep_ghost();
        self.menu.close();
    }

    fn leaving_panels(&self) -> Vec<Panel> {
        let Some((panels, since)) = &self.ghost else {
            return Vec::new();
        };
        let t = since.elapsed().as_secs_f32() / LEAVE_SECS;
        if t >= 1.0 {
            return Vec::new();
        }
        let show = 1.0 - terrane_ui::motion::smooth(t);
        let mut out = panels.clone();
        for p in &mut out {
            p.fade *= show;
            p.tint_top[3] *= show;
            p.tint_bottom[3] *= show;
        }
        out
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
        sky: terrane_app::game::SkyNow,
    ) {
        self.menu.tick_intro(now, intro);
        self.menu.sky = sky;
        if let Some(c) = self.characters.as_mut() {
            c.tick(now);
        }
    }

    fn set_hub_time(&mut self, time: terrane_core::sky::WorldTime) {
        self.book.get_mut().time = time;
    }

    fn splash(&self, ctx: &egui::Context, look: terrane_app::game::SplashLook) {
        splash::paint(ctx, look);
    }

    fn frame(
        &mut self,
        ctx: &egui::Context,
        io: terrane_app::game::MenuIo<'_, Self::Settings, Self::Profile>,
    ) -> Vec<Act> {
        if !io.glass_ok {
            self.menu.glass = false;
        }
        if let Some(sel) = self.characters.as_mut() {
            let mut acts = sel.ui(ctx, io.profile, io.settings.fov_deg);
            if sel.back {
                self.characters = None;
                self.menu.open(Page::Title);
            } else if acts.contains(&Act::Resume) {
                self.active_character = sel.active;
                self.characters = None;
            }
            acts.retain(|a| *a != Act::Resume || self.characters.is_none());
            return acts;
        }
        // A search for an item name also lists its recipes (in a world, not on the title); the list of known items is
        // kept fresh while one is typed.
        if self.menu.on_title_backdrop() {
            self.recipe_items.clear();
        } else if self.menu.search.active() {
            self.recipe_items.refresh(io.profile, io.hud.creative_mode);
        }
        let mut acts = show(ctx, &mut self.menu, io.settings, io.seed);
        // A chosen recipe hit opens the Hearthbook on that item. Hits for other owners stay where the search left them.
        if let Some(item) = self
            .menu
            .pending_jump
            .as_ref()
            .and_then(|hit| recipe_hits::item_of(&hit.target))
        {
            self.menu.pending_jump = None;
            self.book.get_mut().land_on(item);
            acts.push(Act::OpenBook);
        }
        if std::mem::take(&mut self.menu.want_book) {
            acts.push(Act::OpenBook);
        }
        acts
    }

    fn hud_buttons(
        &self,
        ctx: &egui::Context,
        shown: bool,
        keys: [&str; 7],
        mode_glyph: &str,
    ) -> Option<terrane_app::game::HudAct> {
        // The buttons sit under the menus, so they are not drawn or clicked while the menus are open.
        if !shown || self.menu.open {
            return None;
        }
        book::hud_buttons(ctx, keys, mode_glyph)
    }

    fn apply_look(&self, ctx: &egui::Context) {
        apply_look(ctx);
    }

    fn capture_menu(&mut self, name: &str) {
        // `hall_rotunda+characters_pick`: the character screen over the hall (the pose only loads the hall's chunks).
        if let Some(part) = name.split('+').find(|p| p.starts_with("characters_")) {
            self.menu.close();
            self.characters = crate::characters::preset(part);
            return;
        }
        self.characters = None;
        // `hud_book_<page>` shows the Pack's book on that page: `hud_book`, `hud_book_skills`, `hud_book_track_mining`
        // (`_2` for levels 26 to 50). `+tip3` holds slot 3 hovered with its tooltip open, `+tiphead` the header icon.
        if let Some(rest) = name
            .split('+')
            .next()
            .and_then(|b| b.strip_prefix("hud_book"))
        {
            self.menu.close();
            let mut book = self.book.borrow_mut();
            *book = book::Book::default();
            book.pose = Some(1.0);
            book.tip = name.split('+').find_map(|p| match p.strip_prefix("tip")? {
                "head" => Some(book::HEAD_ICON),
                n if n.starts_with("foot") => {
                    n[4..].parse::<usize>().ok().map(|i| book::FOOT_TIP + i)
                }
                n => n.parse().ok(),
            });
            book.page = book::page_named(rest.trim_start_matches('_'));
            // The recipe viewer's presets: `+q=iron` types a search, `+stars` opens the star list, `+tab=used` or
            // `+tab=raw` picks an item page's tab, `+card=1` its second card.
            book.capture_viewer(name);
            return;
        }
        match preset_page(name) {
            Some(preset) => {
                self.menu.open(preset.page);
                // A `hover` preset holds the Options button in its hover pose (see `Menu::hover_button`).
                self.menu.hover_button = if name.split('+').any(|s| s == "hover") {
                    Some(if name.starts_with("pause") {
                        "Updates"
                    } else {
                        "Options"
                    })
                } else {
                    None
                };
                self.menu.tab = preset.tab;
                self.menu.tab_reveal.pose(1.0);
                // `find_<words>` types into the options search and `jump_<label>` lights a row, with `_` for a space,
                // so a capture can show the results list or a row after a jump.
                self.menu.search.clear();
                self.menu.focus = None;
                for part in name.split('+') {
                    if let Some(t) = part.strip_prefix("find_") {
                        self.menu.search.text = t.replace('_', " ");
                    } else if let Some(t) = part.strip_prefix("jump_") {
                        self.menu.focus = Some((t.replace('_', " "), f64::NAN));
                    }
                }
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
            }
            None => self.menu.close(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn closing_the_menu_ends_a_bind_that_was_waiting_for_a_key() {
        // The Controls tab waits for a key after its bind button is clicked. Closing the menu with the pointer (Resume)
        // must end that wait, or the next key press is taken as the bind and walking never sees it.
        let mut menu = Menu::default();
        menu.open(Page::Options);
        menu.listening = Some(0);
        menu.close();
        assert_eq!(menu.listening, None);
    }
}
