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
    /// Open the saved world with this id (the world list's Play, or a world just made): the window switches to its
    /// folder and seed, then hands over to the game's next screen (`Game::world_chosen`).
    OpenWorld(u64),
    /// Use the typed text as the seed (blank means random).
    UseSeed(String),
    RandomSeed,
    /// Set the world clock to this hour of the day (the time picker).
    SetTime(f64),
    /// Set the season, by index 0 to 3 (Spring to Winter), keeping the day within it (the season picker).
    SetSeason(u32),
    /// Hold this weather (a `/weather` word: clear, cloudy, rain, snow, storm), or None to let the climate decide again.
    SetWeather(Option<&'static str>),
    /// Save the world now, and keep playing (Back to Title saves, then the menu goes to the title).
    Save,
    /// Leave the game. The world is saved on the way out.
    Quit,
    /// Close the menus and open the Pack on its book, where the game has set the page it should land on (a search
    /// hit that names a book page, such as an item's recipes).
    OpenBook,
}

/// One figure of a staged scene: which of the game's bodies it wears (an index into the game's own list of bodies), where
/// its feet stand, its pose, a colour pulled over it (`tint` by `tint_amount`, 0 to 1), and an item key held in the right
/// hand, if any.
#[derive(Clone, Debug)]
pub struct SceneFigure {
    pub body: usize,
    pub at: [f32; 3],
    pub pose: terrane_core::anim::Pose,
    pub tint: [u8; 3],
    pub tint_amount: f32,
    pub holds: Option<String>,
}

/// The fixed light of a scene, in place of the world's time and weather: the sky hour (night or day colours), the
/// direction and strength of the direct light, the moon's ambient, and how far the lanterns glow (0 day, 1 night).
#[derive(Clone, Copy, Debug)]
pub struct SceneLight {
    pub hour: f32,
    pub direction: [f32; 3],
    pub strength: f32,
    pub moon: f32,
    pub night: f32,
}

/// A scene the game stages with the world's own renderer: where the camera is and which way it looks, and the figures
/// standing in front of it. While a scene is on, the window shows it in place of the player's view and the player's body.
#[derive(Clone, Debug, Default)]
pub struct Scene {
    pub eye: [f32; 3],
    /// The point the camera looks at.
    pub look: [f32; 3],
    /// The point the world streams round. Fixed for a whole scene, so a camera flight never makes the world thread
    /// re-pick chunks mid-flight. None streams round the eye.
    pub anchor: Option<[f32; 3]>,
    /// A light of its own. None keeps the world's time and weather.
    pub light: Option<SceneLight>,
    pub figures: Vec<SceneFigure>,
}

/// Where the Pack lends the game room for its book (the second face of the Pack, beside Gear), for one frame.
#[derive(Clone, Copy, Debug)]
pub struct BookFrame {
    /// The room the book lays itself out in, at full size and in place. It is taller than `clip` while the book is
    /// still opening, and the book keeps its layout fixed to its top edge.
    pub rect: egui::Rect,
    /// The part of `rect` that is visible now: the book's panel grows from nothing to `rect`, top first.
    pub clip: egui::Rect,
    /// 0 to 1: how far the book has come in. Content fades with it.
    pub alpha: f32,
    /// False while the Pack is moving between its faces: the book draws, but takes no clicks.
    pub live: bool,
}

/// What the book asked for this frame.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BookAct {
    None,
    /// Open the settings (the book's Options tile).
    Options,
    /// Close the Pack (the book's Resume tile).
    Close,
    /// Close the Pack and open the fullscreen world map (the book's Map tile).
    Map,
}

/// A press on one of the HUD's bottom-right buttons: the world map, the hub, the Pack, or the pause menu.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HudAct {
    Map,
    Hub,
    Pack,
    Pause,
    /// The game mode switcher (G).
    Mode,
    /// The portal wheel (the hold key): opens it, and a second press picks.
    Conjure,
    /// The Sack of Sacks: opens the book on it.
    Sacks,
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

/// Half the width of the card `tier_card_ui` draws, so the chat can stay clear of it.
pub const TIER_CARD_HALF_WIDTH: f32 = 220.0;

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
    /// The staged scene for this frame, if the game has one on (a character screen in a hall far from the map).
    /// Default: none.
    fn scene(&self) -> Option<&Scene> {
        None
    }
    /// A world was chosen (from the world list): the game moves on to its next screen. Default: nothing.
    fn world_chosen(&mut self, _world: &str) {}
    /// The window is about to save the player: the game may keep its own copy of the profile (the character file).
    fn profile_saved(&mut self, _profile: &Self::Profile) {}
    /// Draw the book inside the Pack (see `BookFrame`). The game keeps the book's page and motion itself.
    fn book(
        &self,
        ctx: &Context,
        frame: BookFrame,
        hud: &mut Hud,
        profile: &mut Self::Profile,
    ) -> BookAct;
    /// Draw the creative grid into its well of the Pack (Creative mode; see `BookFrame`, which it shares with the book).
    /// The default draws nothing, so a game without a creative grid needs no code here.
    fn creative(
        &self,
        _ctx: &Context,
        _frame: BookFrame,
        _hud: &mut Hud,
        _profile: &mut Self::Profile,
    ) {
    }
    /// Esc inside the book: go back one page. Returns true when it did, false when the book is on its first page.
    fn book_back(&self) -> bool;
    /// The book opens on its first page (called when the Pack opens on the book, and when the book is left).
    fn book_reset(&self);
    /// Turn the open book to its Sack of Sacks page.
    fn book_open_sacks(&self);
    /// Open the settings from the book. `key` is not needed: Back returns to the world.
    fn open_options(&mut self);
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
    /// The glass of a menu that has just closed, fading out over the world. Empty once it is gone.
    fn leaving_panels(&self) -> Vec<Panel> {
        Vec::new()
    }
    /// The title's clock and the sky picker's choices, for this frame. Called only while the menus are open.
    /// `intro` is a fixed time in captures, or None for real time.
    fn tick(&mut self, now: Instant, intro: Option<f32>, sky: SkyNow);
    /// The world clock, for the hub's calendar page. Called every frame.
    fn set_hub_time(&mut self, time: WorldTime);
    /// Draw the open menus into the frame's egui pass, and return what the player asked for.
    fn frame(&mut self, ctx: &Context, io: MenuIo<'_, Self::Settings, Self::Profile>) -> Vec<Act>;
    /// Draw the HUD's bottom-right buttons (map, hub, Pack, pause), each with its key label, and return the one
    /// clicked this frame. `shown` is false while the HUD is hidden. `keys` are the map, hub, Pack and pause key labels.
    fn hud_buttons(
        &self,
        ctx: &Context,
        shown: bool,
        keys: [&str; 7],
        mode_glyph: &str,
    ) -> Option<HudAct>;
    /// Set the menus' look once the egui context exists.
    fn apply_look(&self, ctx: &Context);
    /// Capture presets only: show the menu page a preset name asks for, or close the menus when it asks for none.
    fn capture_menu(&mut self, name: &str);

    /// Draw the launch splash over everything in the egui pass, while the window holds it (see `app/splash.rs`).
    /// Default: nothing, so a game without a splash needs no code here.
    fn splash(&self, _ctx: &Context, _look: SplashLook) {}

    /// The biome under the player, sampled about every half second by the sky (see `app/sky.rs`). `now` is on the
    /// app's clock. Default: nothing.
    fn biome_sampled(&mut self, _biome: terrane_core::terrain::Biome, _now: f32) {}

    /// A capture preset that sets the biome card by hand. Default: nothing.
    fn biome_preset(&mut self, _name: &str, _now: f32) {}

    /// Draws the right-hand info sidebar in the chat's egui pass, in the column `column` (the minimap block's left and right and its bottom, so the sidebar lines up under it). `sky` is this frame's sky and weather. Only called while the HUD shows and the sidebar is on.
    /// Default: nothing.
    fn info_side_ui(
        &self,
        _ctx: &Context,
        _profile: &Self::Profile,
        _sky: &HudFeed,
        _column: egui::Rect,
        _now: f32,
    ) {
    }

    /// A capture preset that poses the sidebar by hand (it shows made-up session gains). Default: nothing.
    fn info_side_preset(&mut self, _name: &str) {}

    /// Once a frame, before the top-middle cards draw. `popups_bottom` is how far down the screen the popup stack
    /// reaches, in points (0 when none shows); `covered` is true while a menu or the Pack is up.
    fn top_middle(&self, _now: f32, _popups_bottom: f32, _covered: bool) {}
    /// Draws the biome card under the season pill, in the chat's egui pass. Default: nothing.
    fn biome_card_ui(&self, _ctx: &Context, _now: f32) {}

    /// One frame's aim for the block info panel: the block under the crosshair (its id and its base name), or None
    /// when there is none or a menu, the Pack or the chat has the screen; and what the selected stack breaks with
    /// (tool class and tier, 0 for bare hands). Default: nothing.
    fn block_aimed(
        &mut self,
        _block: Option<(terrane_core::block::BlockId, &'static str)>,
        _held: (terrane_core::registry::Tool, u8),
        _now: f32,
    ) {
    }

    /// A capture preset that poses the block info panel by hand. Default: nothing.
    fn block_info_preset(&mut self, _name: &str, _now: f32) {}

    /// Draws the block info panel at the top middle, in the chat's egui pass. Default: nothing.
    fn block_info_ui(&self, _ctx: &Context, _now: f32) {}
    /// Draw the talk box of an open conversation with a figure of the crowd (`Hud::talk`). Default: nothing.
    fn talk_ui(&self, _ctx: &Context, _hud: &Hud) {}

    /// A tier of a collection was claimed: `key` is the item, `tier` the tier reached. The game shows its unlock card.
    /// Default: nothing.
    fn tier_up(&mut self, _key: &str, _tier: u32, _now: f32) {}

    /// A creature's kill count reached a new tier (`creature` is its name, `tier` the tier reached). The game shows
    /// its unlock card. Default: nothing.
    fn creature_tier_up(&mut self, _creature: &str, _tier: u32, _now: f32) {}

    /// A pad skill reached `level` (`skill` is its index in the button list). The game shows its level-up card, which
    /// replaces the card showing. Default: nothing.
    fn skill_level_card(&mut self, _skill: usize, _level: u32, _now: f32) {}

    /// The player's overall level reached `level`. The game shows its level-up card. Default: nothing.
    fn profile_level_card(&mut self, _level: u32, _now: f32) {}

    /// Chat lines the game wants written for what it just showed (a line may carry inline glyphs and pixel numbers). Default: none.
    fn take_chat_lines(&mut self) -> Vec<String> {
        Vec::new()
    }

    /// A capture preset that sets the unlock card by hand. Default: nothing.
    fn tier_card_preset(&mut self, _name: &str, _now: f32) {}

    /// Draws the unlock card at the top middle, in the chat's egui pass. `hub_key` is the label of the book key,
    /// shown as a hint. Default: nothing.
    fn tier_card_ui(&self, _ctx: &Context, _now: f32, _hub_key: &str, _profile: &Self::Profile) {}

    /// True while an unlock card is on screen and can be answered by a click or the book key.
    fn tier_card_answerable(&self, _now: f32) -> bool {
        false
    }

    /// True while an unlock card is on screen at all, armed or not. Toasts stay hidden then. Default: false.
    fn tier_card_showing(&self, _now: f32) -> bool {
        false
    }

    /// Dismisses the unlock card. Returns true when there was one.
    fn tier_card_dismiss(&mut self, _now: f32) -> bool {
        false
    }

    /// Turns the open book to the page the unlock card names, the Collections. Default: nothing.
    fn book_show_collections(&self) {}
}

/// What the window tells a HUD readout, one frame's worth: the season, how long until the sun crosses the horizon, the
/// weather, and how far the respawn bed is. The window fills it from its clock and weather; a game draws what it likes from it (`Game::info_side_ui`).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct HudFeed {
    /// The season, 0 to 3.
    pub season: u32,
    /// The sun is above the horizon.
    pub sun_up: bool,
    /// Real minutes until the sun next crosses the horizon (sets when it is up, rises when it is down). Infinite
    /// while the clock is held.
    pub turn_minutes: f32,
    /// How hard it rains, 0 to 1.
    pub rain: f32,
    /// How hard it snows, 0 to 1.
    pub snow: f32,
    /// How much cloud covers the sky, 0 to 1.
    pub overcast: f32,
    /// Blocks from the player to the respawn bed, or None when no bed is set.
    pub bed_blocks: Option<f32>,
    /// How hard the wind blows, 0 calm to 1 a gale.
    pub wind: f32,
    /// The biome under the player.
    pub biome: Option<terrane_core::terrain::Biome>,
    /// The moon's phase, 0 new, 0.5 full, back to 1.
    pub moon_phase: f32,
    /// Whole days left in the season, counting today.
    pub season_days_left: u32,
    /// The nearest waypoint, if any.
    pub place: Option<HudPlace>,
}

/// A place the HUD can point at: its name, and where it lies from the player in blocks (east, south).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct HudPlace {
    pub name: String,
    pub dx: f32,
    pub dz: f32,
}

/// The sky as the pause menu's picker shows it: which choices are lit. The app fills it each frame a menu is open.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SkyNow {
    /// The time choice nearest the clock, and the season's name.
    pub time: &'static str,
    pub season: &'static str,
    /// The weather being held, as its `/weather` word, or None while the climate decides.
    pub held: Option<&'static str>,
    /// What the sky is doing now, in one word for the label ("Clear", "Rain").
    pub weather: &'static str,
}

/// The launch splash for one frame: how far it has faded out (1 is fully shown), how far the start has got
/// (0 to 1), and the line under the bar.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SplashLook {
    pub alpha: f32,
    pub progress: f32,
    pub status: &'static str,
    /// How many of the launch steps in `app::splash::STEPS` have finished (0 to `STEPS.len()`).
    pub steps: usize,
}
