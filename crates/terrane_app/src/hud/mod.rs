//! The game's HUD: the hotbar, the Pack (E), dropped items and pickup.
//!
//! Game code, so it lives in the app and not in the engine. It reads `orvale_core::gameplay` for the bag, the hotbar
//! and rarity, draws the hotbar and the Pack with egui (`show`), and draws drops and the player preview as
//! figures and cubes (`draw_drops`, `draw_preview`). Nothing here touches the world directly: a block that
//! breaks reaches it through `Msg::Broke`, and a drop leaves the world through pickup.

pub mod craft;
pub mod fps;
pub mod frame_graph;
pub mod gain_feed;
pub mod health;
pub mod hide;
pub mod hotbar;
pub mod icon_fx;
pub mod icons;
pub mod item_title;
pub mod model;
pub mod pack;
pub(crate) mod preview;
pub mod readout;
pub mod stack;
pub mod streak;
pub mod xp;

use crate::actor::Frame;
use crate::menu::look;
use egui::{
    pos2, vec2, Align2, Color32, Context, FontFamily, FontId, Id, LayerId, Order, Painter, Pos2,
    Rect, Sense, Vec2,
};
use glam::Vec3;
use orvale_core::gameplay::inventory::{Stack, HOTBAR_SIZE};
use orvale_core::gameplay::item::Gear;
use orvale_core::gameplay::loot;
use orvale_core::gameplay::profile::Profile;
use orvale_core::gameplay::rarity::{self, Rarity};
use orvale_core::gameplay::slots::{self, Slot};
use orvale_core::theme::{self, Rgb};
use terrane_core::block::BlockId;
use terrane_core::noise::smoothstep;
use terrane_core::spring;
use terrane_core::toss::Toss;
use terrane_ui::motion::{self, Tween};

/// A dropped item cannot be picked up for this long after it lands, so a drop is not taken straight back.
pub const PICKUP_DELAY: f32 = 0.6;
/// A thrown item (Q) waits this long before it can be picked up, so the one thrown is not taken straight back.
pub const TOSS_PICKUP_DELAY: f32 = 2.0;
/// Sideways speed of a thrown item along the look direction, in blocks per second.
const TOSS_SPEED: f32 = 6.0;
/// Upward kick added to a thrown item, in blocks per second.
const TOSS_LIFT: f32 = 2.0;
/// Random spread of a thrown item's velocity, per axis, in blocks per second (deterministic from the throw).
const TOSS_SPREAD: f32 = 0.6;
/// Height of a thrown item's hand point below the eye, in blocks.
const TOSS_HAND: f32 = 0.3;
/// How many blocks down the shadow of a thrown item looks for the ground under it.
const SHADOW_SEARCH: i32 = 48;
/// Seconds a thrown item's born time is pushed back once it lands, so no landing or scatter animation replays.
const TOSS_SETTLED_AGE: f32 = 60.0;
/// How near (across the ground, in blocks) the player must be for a drop to fly to them. Was 2.5: a drop two and a
/// half blocks off flew across the room. Two blocks is the reach a player walks past without stopping.
pub const ATTRACT_RANGE: f32 = 2.0;

/// The pull radius in blocks for a Pickup Range bonus over base: each point is one block, never below zero.
pub fn attract_range(extra: f32) -> f32 {
    ATTRACT_RANGE + extra.max(-ATTRACT_RANGE)
}
/// How high above its resting hover a new drop starts, in blocks: it falls from here onto the hover and bounces.
const DROP_FALL: f32 = 0.3;
/// Gravity on a dropped item, in blocks per second squared, for its fall and bounces.
const DROP_GRAVITY: f32 = 14.0;
/// Each bounce rises to this share of the one before it.
const DROP_BOUNCE: f32 = 0.35;
/// Bounces after the first landing. The whole landing ends before `PICKUP_DELAY`, so a drop is never taken mid-bounce.
const DROP_BOUNCES: usize = 2;
/// How long a drop takes to fly from where it lies into the player, in seconds.
pub const FLY_TIME: f32 = 0.35;
/// Gap between drops that take off in the same frame, the longest the gap sums to, and how far a flight swings out
/// sideways at most (blocks).
const STREAM_GAP: f32 = 0.022;
const STREAM_MAX: f32 = 0.22;
const STREAM_BEND: f32 = 0.45;
/// How high a drop's flight arcs above the straight line, in blocks.
const ARC_HEIGHT: f32 = 0.7;
/// After a full bag turns a flying drop away, it waits this long before it may fly again, in seconds.
const RETRY_DELAY: f32 = 1.0;
/// The height of the item above the ground when it hovers, in blocks (the draw's resting hover).
const HOVER: f32 = 0.55;
/// Most drops kept in the world at once. The oldest go first.
const DROP_CAP: usize = 1024;
/// Drops of the same item lying closer than this (across the ground, in blocks) merge into one stack.
pub const MERGE_RANGE: f32 = 1.6;
/// Drops of one item may merge when their heights differ by no more than this (a step, a stair), in blocks.
const MERGE_RISE: f32 = 1.0;
/// How often resting drops look for a neighbour to merge with, in seconds.
const MERGE_EVERY: f32 = 0.1;
/// With more resting material drops than this on the ground, merging reaches `CROWD_MERGE_RANGE` and tops stacks
/// up to the limit, so a swept field ends as a few heaps instead of hundreds of drops drawn every frame.
pub const CROWD_DROPS: usize = 48;
/// The merge reach in a crowd, in blocks.
pub const CROWD_MERGE_RANGE: f32 = 3.2;

/// Crowd merging, on unless `TERRANE_DROP_CROWD=0` (for timing it against the plain reach).
fn crowd_merge() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| std::env::var("TERRANE_DROP_CROWD").map_or(true, |v| v != "0"))
}
/// How long a merged drop takes to slide into the one it joined, in seconds.
pub const MERGE_TIME: f32 = 0.22;
/// How long the pulse lasts on the drop that took in another, in seconds.
const MERGE_POP_TIME: f32 = 0.3;
/// How long a broken block's drop takes to slide from the block's centre to where it rests, in seconds.
const SCATTER_TIME: f32 = 0.35;
/// Drops farther than this from the eye are not drawn, in blocks.
pub const DRAW_RANGE: f32 = 40.0;
/// Within this distance a drop gets its halo and ground pool, in blocks.
const FULL_RANGE: f32 = 12.0;
/// Within this distance a drop gets its rim, in blocks. Past it, a few glowing boxes stand in for it.
const NEAR_RANGE: f32 = 22.0;
/// Most drops drawn in one frame: the nearest are kept.
pub const DRAW_CAP: usize = 96;
/// Most drops drawn in one frame with `drop_lod()` on: the nearest `DETAIL_BUDGET` keep their distance detail, the rest
/// are drawn as the far stand-in (a few boxes), so hundreds of drops cost little.
pub const DRAW_CAP_LOD: usize = 640;
/// With `drop_lod()` on, how many drops (nearest first) may draw as a model; farther ones are stand-ins.
pub const DETAIL_BUDGET: usize = 72;

/// Whether drops past `DRAW_CAP` are drawn as stand-ins (`TERRANE_DROP_LOD`, on by default; `0` restores the old
/// cap of 96 drawn drops).
pub fn drop_lod() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| {
        std::env::var("TERRANE_DROP_LOD")
            .map(|v| v != "0")
            .unwrap_or(true)
    })
}

/// An item lying in the world. It hovers over `ground`, bobs and spins, and glows in its rarity colour.
pub struct Drop {
    pub stack: Stack,
    /// The ground under the item, in blocks: the top of the cell it fell from.
    pub ground: Vec3,
    /// When it landed, in seconds on the app clock.
    pub born: f32,
    /// Shifts this drop's bob and spin, so a row of drops does not move in step.
    phase: f32,
    /// Set while the item flies to the player.
    flight: Option<Flight>,
    /// Until this time on the app clock, the drop may not start a flight (a full bag turned the last one away).
    retry_at: f32,
    /// Where it started, for a drop that slides out to `ground` (a broken block's drop leaves the block's centre).
    from: Vec3,
    /// When it last took in a merged drop, for its pulse. Far in the past when it never has.
    pop: f32,
    /// Set on a drop that merged into another: it slides into that drop and is gone. It is only drawn, never taken.
    ghost: Option<Ghost>,
    /// The app clock time from which the drop may be picked up.
    pickup_at: f32,
    /// Set on a thrown item while it is in the air or sliding: its physics. `ground` follows it each step.
    toss: Option<Toss>,
    /// The app clock time the throw began, so the flight is simulated up to `now - toss_start`.
    toss_start: f32,
    /// The height of the real ground under the item (the top of the solid block below it), for its shadow.
    shadow_y: f32,
    /// Seconds a broken block's drop spends falling to the ground under it before it lands. Zero for most drops.
    fall: f32,
}

/// A drop that has joined another: drawn sliding from where it lay into `to`, shrinking, then removed.
#[derive(Clone, Copy, Debug)]
struct Ghost {
    to: Vec3,
    start: f32,
}

/// An item on its way to the player: it leaves `from` along an arc and reaches `to` after `FLY_TIME`. `to` is
/// updated each frame to the player's centre, so a moving player is followed.
#[derive(Clone, Copy, Debug)]
struct Flight {
    from: Vec3,
    to: Vec3,
    start: f32,
    /// How far the path swings out sideways at its middle, in blocks, signed: drops of a sweep stream in on
    /// different curves instead of one straight line.
    bend: f32,
}

impl Flight {
    /// Where the item is at `now`: a curve that speeds up into the player and rises a little on the way.
    fn position(&self, now: f32) -> Vec3 {
        let t = ((now - self.start) / FLY_TIME).clamp(0.0, 1.0);
        let pull = t * t;
        let swell = (std::f32::consts::PI * t).sin();
        let arc = ARC_HEIGHT * swell;
        let run = self.to - self.from;
        let side = Vec3::new(-run.z, 0.0, run.x).normalize_or_zero() * self.bend * swell;
        self.from.lerp(self.to, pull) + Vec3::Y * arc + side
    }

    /// The item's size on the way in: it swells a little as it lifts off, then shrinks into the player.
    fn scale(&self, now: f32) -> f32 {
        let t = ((now - self.start) / FLY_TIME).clamp(0.0, 1.0);
        (1.0 + 0.18 * (std::f32::consts::PI * (t * 2.0).min(1.0)).sin()) * (1.0 - 0.55 * t * t)
    }
}

/// The height of the real ground under `pos`: the top of the first solid block below it, found by stepping down the
/// column. Looks at most `SHADOW_SEARCH` blocks down; past that, the bottom of the search; the world floor is y = -512.
fn floor_below(pos: [f32; 3], solid: &impl Fn(i32, i32, i32) -> bool) -> f32 {
    let (x, z) = (pos[0].floor() as i32, pos[2].floor() as i32);
    let top = pos[1].floor() as i32;
    for y in (top - SHADOW_SEARCH..=top).rev() {
        if y < terrane_core::BUILD_MIN_Y {
            return terrane_core::BUILD_MIN_Y as f32;
        }
        if solid(x, y, z) {
            return (y + 1) as f32;
        }
    }
    // Nothing solid within the search: the shadow rests at the bottom of it (it has faded long before that).
    (top - SHADOW_SEARCH).max(terrane_core::BUILD_MIN_Y) as f32
}

/// The top of the first solid block at or below cell height `start` in column (`x`, `z`), searching `SHADOW_SEARCH`
/// cells down; the bottom of the search when there is none.
fn floor_from(x: i32, start: i32, z: i32, solid: &impl Fn(i32, i32, i32) -> bool) -> f32 {
    for y in (start - SHADOW_SEARCH..=start).rev() {
        if y < terrane_core::BUILD_MIN_Y {
            return terrane_core::BUILD_MIN_Y as f32;
        }
        if solid(x, y, z) {
            return (y + 1) as f32;
        }
    }
    (start - SHADOW_SEARCH).max(terrane_core::BUILD_MIN_Y) as f32
}

/// How strong a thrown item's shadow is, by its height above the ground under it (blocks): full on the ground, gone
/// from 1.5 blocks up, eased between.
pub fn shadow_fade(height: f32) -> f32 {
    1.0 - smoothstep(0.3, 1.5, height)
}

/// A deterministic value in [0, 1) from a seed and an index (a small integer hash), for a throw's spread.
fn unit_noise(seed: u32, k: u32) -> f32 {
    let mut h = seed ^ k.wrapping_mul(0x85EB_CA6B);
    h ^= h >> 16;
    h = h.wrapping_mul(0x7FEB_352D);
    h ^= h >> 15;
    h = h.wrapping_mul(0x846C_A68B);
    h ^= h >> 16;
    (h >> 8) as f32 / 16_777_216.0
}

/// How far above its hover a drop is `age` seconds after it spawned, in blocks. It starts `DROP_FALL` up, falls onto
/// the ground under it and bounces `DROP_BOUNCES` times, each bounce lower. It is zero once the landing is over, so
/// the drop then rests on its hover. Each arc is a parabola that meets the ground at both ends.
fn landing_height(age: f32) -> f32 {
    let mut t = age.max(0.0);
    let fall = (2.0 * DROP_FALL / DROP_GRAVITY).sqrt();
    if t < fall {
        return DROP_FALL - 0.5 * DROP_GRAVITY * t * t;
    }
    t -= fall;
    let mut apex = DROP_FALL;
    for _ in 0..DROP_BOUNCES {
        apex *= DROP_BOUNCE;
        let span = 2.0 * (2.0 * apex / DROP_GRAVITY).sqrt();
        if t < span {
            let u = t - span * 0.5;
            return apex - 0.5 * DROP_GRAVITY * u * u;
        }
        t -= span;
    }
    0.0
}

/// The Pack's faces. One panel holds them: each is a well above the bag, and a switch shrinks one while the next
/// grows. From the top: the book, the creative grid, then gear and crafting just above the bag.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Face {
    #[default]
    Gear,
    Book,
    Creative,
    /// A block's menu (the anvil, the enchanting table), opened by a right-click on the block, never by a button. It
    /// shares the creative face's well: the Pack morphs to it the same way (`Hud::station_shown` picks what the well
    /// draws).
    Station,
}

/// The `book_jump` key that turns the book to its Workbench page (the crafting table's menu).
pub const BENCH_JUMP: &str = "@workbench";

/// The HUD's state. The bag, hotbar and equipment are in the `Profile`, which the app owns.
#[derive(Default)]
pub struct Hud {
    /// The player's health, copied in by the app each frame (see `orvale_core::health`). The bar and the red
    /// screen edge read it.
    pub vitals: orvale_core::health::Vitals,
    /// Blocks added to `ATTRACT_RANGE` by the Pickup Range stat, set by the app each frame. Zero is the base.
    pub pickup_extra: f32,
    /// A brief glow at the screen's edges, 1 just struck to 0 gone, and its colour: a critical hit, a level up. The
    /// app sets and fades it (`App::flash_edges`).
    pub edge_flash: f32,
    pub edge_rgb: [u8; 3],
    /// Seconds the glow holds at full before it starts to fade.
    pub edge_hold: f32,
    /// The glow adds light (a crit: stays warm over any colour) instead of mixing over the picture.
    pub edge_add: bool,
    /// Items waiting out an ability cooldown: the item key and the share of the cooldown left (1 just used, 0 ready).
    /// The hotbar shades each such item's cell from the bottom by that share.
    pub cooldowns: Vec<(&'static str, f32)>,
    /// Sounds the Hud asks for this frame (a pickup, a drop, a Pack or book change). The app drains them each frame and
    /// plays them, so the Hud itself never touches audio.
    pub cues: Vec<orvale_core::sound::Event>,
    /// A food in the Pack was right-clicked: the bag slot to eat. The app takes it each frame (`app/eating.rs`).
    pub eat_request: Option<usize>,
    /// The space the minimap took last frame (frame and plate), set by the app; the food diamonds sit left of it.
    pub map_rect: Option<Rect>,
    /// Enchant bursts the Hud asks for this frame: the shimmer colour and whether it was a surge. The app drains them
    /// each frame and throws them round the player (`orvale_core::enchant_fx`).
    pub enchant_bursts: Vec<([u8; 3], bool)>,
    /// XP orbs in the world and the XP bar's motion (`hud::xp`).
    pub xp: xp::XpHud,
    /// Pickup pops the Hud asks for this frame: where, the item's colour and the step in the pickup chain. The app
    /// drains them and throws them (`orvale_core::pickup_fx`).
    pub pickup_bursts: Vec<([f32; 3], [u8; 3], u8)>,
    /// The "+N" beside the crosshair while a run of pickups goes on, and the icons it bursts into (`streak`).
    pub streaks: streak::Streaks<Stack>,
    /// The most burst icons on screen, from the settings (the app writes it each frame); 0 is no burst.
    pub pickup_icons: u8,
    /// A capture's pinned clock for the streaks.
    pub streak_clock: Option<f32>,
    /// Whole-frame times while icons fly, for `TERRANE_AB_UI_TIMING=1`.
    pub streak_timer: streak::BurstTimer,
    /// The run of pickups, for the chime that climbs (`pickup_feel`).
    pub chain: orvale_core::pickup_fx::Chain,
    /// The app clock at the last `glints` call.
    pub glint_seen: f32,
    /// The Pack is open (E). While it is, the mouse is free and the world does not dig.
    pub pack_open: bool,
    /// The label of the key bound to the Hearthbook and to the Pack, as the player set them in Settings (for example
    /// "M" or "Ctrl + Z"). The app writes these each frame, so a rebind shows at once. Empty until the first frame.
    pub hub_key: String,
    pub pack_key: String,
    /// How far the Pack has opened: a shared `motion::Tween`, 0 shut to 1 open. It plays toward `pack_open`.
    pub pack_motion: Tween,
    /// The Pack's face: gear and crafting, the Hearthbook or the creative grid. It stays set while the Pack closes, so
    /// the closing panel keeps the face it had. `book_open` and `creative_open` say which face is open now.
    pub face: Face,
    /// How much of the Pack's room each face holds: gear (`gear_t`), book (`book_t`) and creative (`creative_t`).
    /// Each plays toward 1 for the face showing and 0 for the others; `pack::weights` shares the room between them, so
    /// a switch shrinks one well while the next grows, and a quick second switch turns round from where it is.
    pub gear_t: Tween,
    /// The Pack is open on its book (M). Set with `face`; false once the Pack closes.
    pub book_open: bool,
    /// How far the book has replaced gear and crafting: a shared `motion::Tween`, 0 gear to 1 book. Gear and crafting
    /// shrink away and the book grows in, both vertically (see `pack::show`).
    pub book_t: Tween,
    /// When the current book swap began (wall clock). Past its own span the swap lands at once, so a slow frame rate
    /// cannot hold the book's clicks off for seconds (see `pack::show` and `book_live`).
    pub book_since: Option<std::time::Instant>,
    /// What the book asked for in the last Pack frame (Options, Close). The app takes it once per frame.
    pub book_act: Option<crate::game::BookAct>,
    pub drops: Vec<Drop>,
    /// Items that no longer fit among `DROP_CAP` drops, coalesced by material. They go into the bag as space allows
    /// (`flush_overflow`); nothing a break dropped is ever deleted.
    overflow: Vec<Stack>,
    storm: storm::StormState,
    /// When the overflow next tries the bag, on the app clock.
    overflow_at: f32,
    /// Fresh per break: salts the crop-drop rolls so the same plant gives different drops each time.
    pub break_nonce: u32,
    /// When the last crop-cut sound played: a Reap cuts dozens in one frame, and one sound stands for them.
    pub cut_sound_at: Option<f32>,
    /// Farming XP earned by crop breaks this frame; the app pays it out before it borrows the GPU (`farming_xp`).
    pub pending_farming_xp: u64,
    /// Mining and Foraging XP earned by breaks this frame, paid out the same way.
    pub pending_mining_xp: u64,
    pub pending_foraging_xp: u64,
    /// Whether broken crops give seeds where the player is (false in the Garden, `garden_rules::drops_seeds`). Set by
    /// the app each frame.
    pub no_seed_drops: bool,
    /// The Garden replants a broken crop at once, so the replant takes one of the dropped crop (`garden_rules::after_replant`).
    pub auto_replant: bool,
    /// The bag slot selected in the Pack; Q drops from it while the Pack is open.
    pub selected: usize,
    /// Where the Pack's head-look points, from -1 to 1 on each axis, or `None` when the pointer is off the window.
    /// Where the pointer is, in egui points, while the HUD is shown. The Pack's dwarf turns toward it.
    pub pointer: Option<egui::Pos2>,
    /// A pointer position for a capture, as fractions of the screen. Set by the capture presets, not by the player.
    pub demo_pointer: Option<[f32; 2]>,
    pub preview: preview::Preview,
    /// Hides the HUD. Set in capture mode for every preset that is not a `hud_*` one, so the scenery shots stay as they were.
    pub hidden: bool,
    /// A sleep's fade over the whole screen, 0 (none) to 1 (full night shade), and its colour. Set by the app each frame.
    pub sleep_fade: f32,
    pub sleep_shade: [u8; 3],
    /// The line under a sleep's fade while the sleeper lies down (how to get up). Empty for none.
    pub sleep_hint: &'static str,
    /// When resting drops next look for a neighbour to merge with (`merge_drops`), on the app clock.
    merge_at: f32,
    /// Sample drops a capture asked for, as (eye, forward), waiting until the terrain under them has arrived.
    pub demo_drops: Option<(Vec3, Vec3)>,
    /// The `hud_drops_plank` capture also drops a plank and a glow stone beside the sample drops (see `spawn_plank_demo`).
    pub demo_plank: bool,
    /// The `hud_drops_rarity` capture: a row of drops, one sword per rarity, plain in front and enchanted behind.
    pub demo_rarity: bool,
    /// The crafting window is open (from the Pack's crafting button).
    pub craft_open: bool,
    /// How far the crafting window has slid in: a shared `motion::Tween`, 0 just opened to 1 in place.
    pub craft_t: Tween,
    /// What the recipe book's search bar holds.
    pub craft_search: String,
    /// The recipe book's Craftable toggle: only recipes that can be made now (true), or every unlocked one (false).
    pub craft_craftable: bool,
    /// The recipe last clicked in the book, kept for its footer.
    pub craft_pick: Option<&'static str>,
    /// Seconds until recipes are unlocked from what the player holds again.
    unlock_in: f32,
    /// The Pack is open on its creative face (E in Creative mode). Set with `face`; false once the Pack closes.
    pub creative_open: bool,
    /// The creative window's selected tab: 0 is All, then the categories in order.
    pub creative_tab: usize,
    /// The creative window's search text.
    pub creative_search: String,
    /// A text field in the book (the recipe viewer's search) has the keyboard. The game then plays no keys but Escape,
    /// the way it does while the crafting or creative search is open. The book sets it each frame it draws.
    pub menu_typing: bool,
    /// An item page the book should turn to the next frame it draws: a right-click on a recipe in the crafting
    /// window sets it with the book's face, and the game's book takes it.
    pub book_jump: Option<&'static str>,
    /// The block menu the Pack is open on (a right-click on its block set it), and whether the shared creative well
    /// draws it (true from the open until the creative face is chosen).
    pub station: Option<orvale_core::gameplay::station::Station>,
    pub station_shown: bool,
    /// Every chest and furnace in the world with what it holds (`orvale_core::containers`), and the one whose menu the
    /// Pack is open on. The app ticks, saves and loads the map; the block menu draws and edits it.
    pub containers: orvale_core::containers::Containers,
    pub container_at: Option<orvale_core::containers::Pos>,
    /// Every painted banner (`orvale_core::banner_designs`), by its lower cell; the app loads and saves the map. The
    /// banner whose menu the Pack is open on: its lower cell and its block as it stands (the cloth colour).
    pub banner_designs: orvale_core::banner_designs::Designs,
    pub banner_at: Option<([i32; 3], BlockId)>,
    /// A cloth colour picked in the banner menu, for the app to send to the world: the banner's lower cell and the
    /// colour (`dyes::COLOURS` order).
    pub banner_recolour: Option<([i32; 3], usize)>,
    /// The ink the banner menu paints a new glyph in (`banner_designs::INKS`), kept between banners.
    pub banner_ink: Option<usize>,
    /// The trader the Pack is open on (a right-click on a figure with a trade): its offers as they stand. The pick
    /// opens the detail panel; a request asks the app to make that trade; the note says how the last one went (text,
    /// whether it went through, seconds shown); the catalogue's scroll; seconds since the last trade went through.
    pub trade: Option<orvale_core::villagers::sim::TradeView>,
    pub trade_pick: Option<usize>,
    /// The offer to trade and whether to repeat it until stock, purse or bag runs out (shift right-click).
    pub trade_request: Option<(usize, bool)>,
    pub trade_note: Option<(String, bool, f32)>,
    pub trade_scroll: f32,
    pub trade_flash: f32,
    /// An open conversation with a figure of the crowd (the talk box).
    pub talk: Option<orvale_core::villagers::dialogue::Talk>,
    /// Which way each chest opened this session faces (`models::chest_quarter`), read from its block when it was used:
    /// the lid is drawn turned to match.
    pub chest_facing: std::collections::HashMap<[i32; 3], u8>,
    /// A chest being opened from a closed Pack: its place and the seconds left before the panel rises, so the lid is
    /// seen lifting first (`CHEST_PEEK`; ticked by `chest_peek_tick`).
    pub chest_peek: Option<([i32; 3], f32)>,
    /// The bag slot of the gear the block menu works on, and, for the anvil's second job, the slot given up.
    pub station_slot: Option<usize>,
    /// The anvil's second piece: the one merged onto `station_slot` (a book, or the same item) and used up.
    pub station_other: Option<usize>,
    /// The enchanting table's picked row and level, as indexes into the offers the game lists.
    pub station_row: usize,
    /// The enchanting table's mode: bind to a new book (true) or enchant the picked piece.
    pub station_book: bool,
    pub station_level: u32,
    /// A line the block menu shows under its action (why a job was refused, or what it did), with its colour and how
    /// long it has been up, in seconds.
    pub station_note: Option<(String, [u8; 3], f32)>,
    /// How many times a block menu rolled, so two rolls in one clock tick differ.
    pub station_rolls: u64,
    /// The first visible row of the creative grid (the target).
    pub creative_scroll: usize,
    /// The grid's scroll as it eases toward `creative_scroll`, in rows.
    pub creative_scroll_pos: f32,
    /// The creative face's share of the Pack's room (see `gear_t`).
    pub creative_t: Tween,
    /// The shared well's growth over the gear face (`pack::well_extra`), eased toward the grid's or the open block
    /// menu's own size so a menu is no taller than its content.
    pub well_extra: f32,
    /// A tab change: 0 at the switch, 1 once the new tab has settled.
    pub creative_turn: Tween,
    /// Creative mode is on (set each frame by the app). The Pack's gear face then shows the creative tabs.
    pub creative_mode: bool,
    /// Shift is held, from the app's pressed keys (set each frame), so a scripted run sees it as a player does.
    pub shift_held: bool,
    /// A stack dragged from the creative grid, held under the pointer until it is dropped on an empty hotbar slot.
    pub creative_held: Option<orvale_core::gameplay::inventory::Stack>,
    /// A stack taken from the creative grid by a click, held on the pointer until a slot takes it. It is not in any
    /// slot, so closing the creative window gives it back to the bag.
    pub creative_hand: Option<orvale_core::gameplay::inventory::Stack>,
    /// Whole stacks the Pack let go of this frame (a carried stack clicked or released on blank space). The app
    /// throws each out of the player's hand like Ctrl+Q, since it knows the eye, look and collision.
    pub throw_out: Vec<orvale_core::gameplay::inventory::Stack>,
    /// The creative grid's rectangle while the window is open (set by the game each frame). A bag or hotbar stack
    /// released over it is thrown away.
    pub creative_trash: Option<Rect>,
    /// The last craft failed, so the window says why.
    pub craft_failed: bool,
    /// How far the crafting window's recipe list is scrolled, in points from its top.
    pub craft_scroll: f32,
    /// Every crafting cell: the Pack's 2 by 2 grid (cells 0 to 3), then the Hearthbook Workbench's 3 by 3 grid
    /// (from `slots::BENCH`). Each holds the materials really in it (they left the bag), `None` when empty.
    pub grid: slots::AllCells,
    /// The recipe the recipe book filled the grid for. It wins when two recipes fit the cells; cleared when the grid empties.
    pub grid_prefer: Option<&'static str>,
    /// The screen this frame, in egui points. Set by `show`.
    pub screen: Option<Rect>,
    /// The Pack's clear cutout, where the dwarf stands, in egui points. Set by the Pack while it is open.
    pub preview_rect: Option<Rect>,
    /// The stack a drag is carrying, if one is in progress. See `drag`.
    pub drag: Option<Drag>,
    /// Every slot drawn this frame with its rectangle, for finding where a drop lands.
    pub slots: Vec<(Slot, Rect)>,
    /// Slots whose stack just landed, with how long ago (seconds). They pop in as the age runs out.
    pub pops: Vec<(Slot, f32)>,
    /// Pickup bursts over slots that just gained a stack: the slot, seconds since, the item's colour (`icon_fx`).
    pub bursts: Vec<(Slot, f32, [u8; 3])>,
    /// The stack under the pointer this frame, whose tooltip is drawn at the end of the frame.
    pub tip: Option<Stack>,
    /// Where a demo tooltip sits, for a capture. Unset, the tooltip sits at the pointer.
    pub tip_at: Option<egui::Pos2>,
    /// Draw the sample tooltip (six stat lines with breakdowns) instead of the stack's own, for the side-by-side capture.
    pub tip_sample: bool,
    /// A demo drag or tooltip a capture asked for. Set by the capture script, started by `drag::arm_demo`.
    pub demo: Option<Demo>,
    /// True while the hotbar is drawn under the glass (the Pack is open and glass is on). Set by the app each frame.
    pub under_glass: bool,
    /// The hotbar's frame motion (`hotbar::Motion`), stepped each frame by `show_hotbar`.
    pub hotbar_motion: hotbar::Motion,
    /// The talisman pouch's drop area, set by its page while the page is drawn this frame. `update` moves it to
    /// `pouch_seen` at the end of the frame.
    pub pouch_now: Option<Rect>,
    /// The pouch's drop area as drawn last frame. While it is set, a shift-click on a talisman in the bag sends it into
    /// the pouch, and a talisman flying in aims for it.
    pub pouch_seen: Option<Rect>,
    /// When (egui time, seconds) the pouch last refused a talisman: full, or the bag had no room for one coming out.
    /// The page flashes its capacity pill.
    pub pouch_refused: Option<f64>,
}

/// A fresh profile for a new game: hotbar keys 1 to 9 point at bag slots 1 to 9.
pub fn fresh_profile() -> Profile {
    let mut profile = Profile::new();
    for key in 0..HOTBAR_SIZE {
        profile.hotbar.bind(key, key);
    }
    profile
}

/// Fills the bag for a `hud_*` capture: a few materials, a reforged axe on hotbar key 3, two pieces of armour, the
/// four Equipment pieces, and, when `drops` is set, three drops on the ground ahead of the eye. `floor` gives the ground under a
/// spot, so the drops land on the terrain. Only the capture scripts call this.
pub fn demo(hud: &mut Hud, profile: &mut Profile, eye: Vec3, forward: Vec3, drops: bool) {
    let _ = profile.inventory.add_material("orvale:oak_log", 64);
    let _ = profile.inventory.add_material("orvale:sap", 9);
    let _ = profile.inventory.add_material("oak_sapling", 4);
    let _ = profile.inventory.add_material("orvale:gem_dust", 2);
    let mut axe = Gear::new("orvale:oak_axe");
    axe.prefix = Some("orvale:swift");
    let _ = profile.inventory.add_gear(axe);
    let _ = profile.inventory.add_gear(Gear::new("orvale:hearth_cloak"));
    let _ = profile
        .inventory
        .add_gear(Gear::new("orvale:amber_pendant"));
    // The axe sits in bag slot 4: hotbar key 3 points there. The cloak and necklace are worn.
    // Eight logs and two sap in the 2 by 2 grid, the axe's real counts, so the output shows the axe the bag can make.
    hud.grid = [None; slots::CELLS];
    hud.grid[0] = Some(("orvale:oak_log", 8));
    hud.grid[1] = Some(("orvale:sap", 2));
    profile.hotbar.bind(2, 4);
    profile.hotbar.select(2);
    hud.selected = 4;

    let _ = profile.equip(5);
    let _ = profile.equip(6);
    // Gloves and a belt as well, so all four Equipment slots are filled, in three tiers.
    for key in ["orvale:delver_gloves", "orvale:twine_belt"] {
        if let Ok(at) = profile.inventory.add_gear(Gear::new(key)) {
            let _ = profile.equip(at);
        }
    }
    // Blocks and a plant, so the hotbar and the Pack show block and plant icons beside the gear.
    let _ = profile.inventory.add_material("grass_tuft", 12);
    let _ = profile.inventory.add_material("cobble", 32);
    let _ = profile.inventory.add_material("grass", 16);
    // The storage rows start after the hotbar's slots, so they hold their own stacks, not the hotbar's.
    for (k, (key, count)) in [
        ("orvale:oak_log", 40),
        ("orvale:gem_dust", 12),
        ("oak_sapling", 20),
    ]
    .into_iter()
    .enumerate()
    {
        let slot = HOTBAR_SIZE + k * 3;
        profile
            .inventory
            .set_slot(slot, Some(Stack::Material { key, count }));
    }
    // A Talismans bag part full (the Hearthbook's Talismans page), with one charm outranked by a better one.
    for key in [
        "orvale:undying_hearth",
        "orvale:heart_geode",
        "orvale:mining_crest_iii",
        "orvale:cairn_totem",
        "orvale:fang_necklace",
        "orvale:seers_eye",
        "orvale:silver_pick_charm",
        "orvale:swift_feather",
        "orvale:health_sigil",
        "orvale:ember_shard",
    ] {
        let _ = profile.talismans.insert(Gear::new(key));
    }
    // A Companions pen with a levelled fox at your side (the Hearthbook's Companions page).
    for (key, xp) in [
        ("orvale:ember_fox", 5200),
        ("orvale:cairn_owl", 900),
        ("orvale:hearth_cat", 2400),
        ("orvale:ridge_wolf", 300),
        ("orvale:meadow_bee", 0),
    ] {
        let _ = profile.companions.insert(Gear::new(key));
        profile.companions.set_xp(key, xp);
    }
    profile.companions.set_active("orvale:ember_fox");
    hud.demo_drops = drops.then_some((eye, forward));
}

/// Puts one item on hotbar key 1 and selects it, for the `hand_hold_*` captures: `grass` a grass tuft, `block` a
/// cobble block, `axe` the oak axe.
pub fn demo_hold(profile: &mut Profile, what: &str) {
    // `<item>_ench` holds the item with Keenedge V on it, to see the held enchant glint and outline.
    if let Some((item, tail)) = what.split_once("_ench") {
        model::set_shine_demo(tail.trim_start_matches('_'));
        if let Some(Stack::Gear(mut gear)) =
            orvale_core::gameplay::creative::stack_for(&format!("orvale:{item}"), 1)
        {
            orvale_core::gameplay::enchant::force(&mut gear, "orvale:keenedge", 5);
            let _ = profile.inventory.add_gear(gear);
            profile.hotbar.bind(0, 0);
            profile.hotbar.select(0);
            return;
        }
    }
    let _ = match what {
        "grass" => profile.inventory.add_material("grass_tuft", 8),
        "block" => profile.inventory.add_material("cobble", 8),
        "axe" => profile
            .inventory
            .add_gear(Gear::new("orvale:oak_axe"))
            .map(|_| ()),
        // Any other name is a catalogue item (a block, material or gear piece), held as the creative menu gives it.
        item => match orvale_core::gameplay::creative::stack_for(&format!("orvale:{item}"), 8) {
            Some(Stack::Material { key, count }) => profile.inventory.add_material(key, count),
            Some(Stack::Gear(gear)) => profile.inventory.add_gear(gear).map(|_| ()),
            None => Ok(()),
        },
    };
    profile.hotbar.bind(0, 0);
    profile.hotbar.select(0);
}

/// Puts the sample drops ahead of the eye, each on the ground `floor` gives under it. The app calls this once the
/// terrain has arrived (see `App::frame`), because the ground under the spots is not known before that.
pub fn spawn_demo(hud: &mut Hud, eye: Vec3, forward: Vec3, floor: impl Fn(Vec3) -> Vec3) {
    let ahead = Vec3::new(forward.x, 0.0, forward.z).normalize_or_zero();
    let side = Vec3::new(-ahead.z, 0.0, ahead.x);
    let ground = Vec3::new(eye.x, eye.y - terrane_core::player::EYE_HEIGHT, eye.z);
    let at = |along: f32, across: f32| floor(ground + ahead * along + side * across);
    if hud.demo_rarity {
        // One sword per rarity (capture-only override), plain in the near row and enchanted in the far row.
        let swords = [
            "orvale:wood_sword",
            "orvale:stone_sword",
            "orvale:iron_sword",
            "orvale:azure_sword",
            "orvale:verdant_sword",
            "orvale:sunbrass_sword",
            "orvale:glow_steel_sword",
        ];
        for (i, (item, r)) in swords.into_iter().zip(rarity::ALL).enumerate() {
            model::force_drop_rarity(item, r);
            let across = -2.6 + 0.8 * i as f32;
            hud.spawn(Stack::Gear(Gear::new(item)), at(3.6, across), 0.0);
            let mut gear = Gear::new(item);
            gear.enchants = vec![orvale_core::gameplay::enchant::Enchantment {
                key: "orvale:keenedge",
                level: 2,
            }];
            hud.spawn(Stack::Gear(gear), at(4.8, across), 0.0);
        }
        return;
    }
    hud.spawn(
        Stack::Material {
            key: "orvale:oak_log",
            count: 1,
        },
        at(3.0, -1.0),
        0.0,
    );
    hud.spawn(
        Stack::Material {
            key: "orvale:gem_dust",
            count: 1,
        },
        at(3.2, 0.0),
        0.0,
    );
    hud.spawn(
        Stack::Gear(Gear::new("orvale:hearth_cloak")),
        at(2.8, 1.1),
        0.0,
    );
    // A heap of cobble: three drops close together, which merge into one stack of three.
    for k in 0..3 {
        hud.spawn(
            Stack::Material {
                key: "cobble",
                count: 1,
            },
            at(3.6 + 0.15 * k as f32, -1.6 + 0.2 * k as f32),
            0.0,
        );
    }
    hud.spawn(
        Stack::Material {
            key: "grass_tuft",
            count: 1,
        },
        at(3.4, -0.5),
        0.0,
    );
    hud.spawn(
        Stack::Material {
            key: "grass",
            count: 1,
        },
        at(3.6, 0.8),
        0.0,
    );
    // Enchanted gear: the drop shows the held item's outline and glint (`model::draw_shine`).
    for (item, along, across) in [
        ("orvale:rime_sword", 2.6, -0.2),
        ("orvale:rime_pickaxe", 3.0, 0.6),
    ] {
        let mut gear = Gear::new(item);
        gear.enchants = vec![orvale_core::gameplay::enchant::Enchantment {
            key: "orvale:keenedge",
            level: 2,
        }];
        hud.spawn(Stack::Gear(gear), at(along, across), 0.0);
    }
}

/// Drops a plank and a glow stone on the ground ahead of the eye, for the `hud_drops_plank` capture: the plank is the
/// item from the report of a streaky drop, the glow stone a glowing block beside it. Same spots as `spawn_demo` uses.
pub fn spawn_plank_demo(hud: &mut Hud, eye: Vec3, forward: Vec3, floor: impl Fn(Vec3) -> Vec3) {
    let ahead = Vec3::new(forward.x, 0.0, forward.z).normalize_or_zero();
    let side = Vec3::new(-ahead.z, 0.0, ahead.x);
    let ground = Vec3::new(eye.x, eye.y - terrane_core::player::EYE_HEIGHT, eye.z);
    let at = |along: f32, across: f32| floor(ground + ahead * along + side * across);
    hud.spawn(
        Stack::Material {
            key: "plank",
            count: 1,
        },
        at(2.6, 0.2),
        0.0,
    );
    hud.spawn(
        Stack::Material {
            key: "glow_stone",
            count: 1,
        },
        at(3.0, 1.0),
        0.0,
    );
}

/// Seconds a chest's panel waits after the click, so its lid is seen lifting.
pub const CHEST_PEEK: f32 = 0.3;

impl Hud {
    /// Advance the Pack's open motion and the face weights by `dt`. A face switch must not outlive its own time on the
    /// wall clock: the step moves a little per frame, so at a low frame rate a switch could run for seconds and keep
    /// the new face's clicks off. Past its longest span it lands, at any frame rate.
    pub fn step_pack_motion(&mut self, dt: f32) {
        self.pack_motion.step(dt);
        self.gear_t.step(dt);
        self.book_t.step(dt);
        self.creative_t.step(dt);
        let moving = self.gear_t.moving() || self.book_t.moving() || self.creative_t.moving();
        if moving
            && self
                .book_since
                .is_some_and(|t| t.elapsed().as_secs_f32() > pack::BOOK_SWAP_MAX_SECS)
        {
            self.pose_face();
        }
    }

    /// Whether a face switch is still playing.
    pub fn face_moving(&self) -> bool {
        self.gear_t.moving() || self.book_t.moving() || self.creative_t.moving()
    }

    /// Open or close the Pack. The flag and its open motion change together, so the Pack plays its own open or close.
    pub fn set_pack_open(&mut self, open: bool) {
        if open != self.pack_open {
            self.cues.push(if open {
                orvale_core::sound::Event::MenuOpen
            } else {
                orvale_core::sound::Event::MenuClose
            });
        }
        self.pack_open = open;
        self.pack_motion.go(open);
    }

    /// Turns the open Pack to `face`. The face showing shrinks toward its edge while the new one grows in the same
    /// panel (`pack::show`); the bag and the hotbar never move. The switch plays from where it is, so a quick second
    /// press turns it round without a jump. The crafting window closes away from the gear face.
    pub fn set_face(&mut self, face: Face) {
        if face != self.face && self.pack_open {
            self.cues.push(orvale_core::sound::Event::PageTurn);
        }
        if face == Face::Creative && !self.creative_open {
            // The grid comes in with its own turn, and each opening starts with nothing typed, so the empty
            // search's close key works (Nate, 9 Dec).
            self.creative_turn.pose(0.0);
            self.creative_turn.go(true);
            self.creative_search.clear();
        }
        if face == Face::Creative {
            self.station_shown = false;
        }
        for t in [&mut self.gear_t, &mut self.book_t, &mut self.creative_t] {
            if !t.moving() {
                // At rest each takes the face timings (longer than a menu's: it is a bigger move).
                let at = t.linear();
                *t = Tween::new(pack::BOOK_OPEN_SECS, pack::BOOK_CLOSE_SECS);
                t.pose(at);
            }
        }
        self.book_since = Some(std::time::Instant::now());
        self.face = face;
        self.book_open = face == Face::Book;
        self.creative_open = face == Face::Creative;
        self.gear_t.go(face == Face::Gear);
        self.book_t.go(face == Face::Book);
        self.creative_t
            .go(face == Face::Creative || face == Face::Station);
        if face != Face::Gear {
            self.craft_open = false;
        }
    }

    /// Puts every face weight at rest where `face` says: the face showing full, the others gone.
    pub fn pose_face(&mut self) {
        self.gear_t
            .pose(f32::from(u8::from(self.face == Face::Gear)));
        self.book_t
            .pose(f32::from(u8::from(self.face == Face::Book)));
        self.creative_t.pose(f32::from(u8::from(
            self.face == Face::Creative || self.face == Face::Station,
        )));
    }

    /// A right-click on block `id`: opens its menu when the block is a station. `None` when it is not one (the click
    /// goes on to place a block). `Some(grab)` when it opened: `Some(true)` when the Pack was shut and has opened, so
    /// the app takes the mouse off the world; `None` inside when the Pack was already open.
    pub fn use_block(&mut self, id: BlockId, cell: [i32; 3]) -> Option<Option<bool>> {
        use orvale_core::containers::{Container, Kind};
        use orvale_core::gameplay::station::Station;
        self.banner_at = None;
        self.trade = None;
        if let Some(kind) = Kind::of_block(id) {
            // A chest or furnace opens its own contents, made empty the first time it is opened.
            let c = self
                .containers
                .entry(cell)
                .or_insert_with(|| Container::new(kind));
            if c.kind != kind {
                *c = Container::new(kind);
            }
            self.station = None;
            self.container_at = Some(cell);
            if let Some(q) = orvale_core::models::chest_quarter(id) {
                self.chest_facing.insert(cell, q);
                // From a closed Pack the panel waits a moment, so the lid is seen lifting before the glass rises.
                if !self.pack_open && self.pack_motion.hidden() {
                    self.chest_peek = Some((cell, CHEST_PEEK));
                    return Some(Some(true));
                }
            }
            return Some(self.open_station_face());
        }
        let station = Station::of_block(id)?;
        let opened = if station.is_workbench() {
            // The crafting table is the book's Workbench page: the book turns to it the next frame it draws.
            self.book_jump = Some(BENCH_JUMP);
            self.container_at = None;
            if self.pack_open && self.face == Face::Book {
                None
            } else if self.pack_open {
                self.set_face(Face::Book);
                None
            } else {
                self.open_face(Face::Book);
                Some(true)
            }
        } else {
            self.station = Some(station);
            self.container_at = None;
            // A wooden knock as the block's menu comes up.
            self.cues.push(orvale_core::sound::Event::TableOpen);
            self.open_station_face()
        };
        Some(opened)
    }

    /// A right-click on a banner (`lower` is its lower cell): opens the banner menu in the Pack's shared well. Returns
    /// what `use_block` returns when it opens.
    pub fn open_banner(&mut self, id: BlockId, lower: [i32; 3]) -> Option<bool> {
        self.trade = None;
        self.station = None;
        self.container_at = None;
        self.banner_at = Some((lower, id));
        self.cues.push(orvale_core::sound::Event::TableOpen);
        self.open_station_face()
    }

    /// Opens the trade menu on `view` in the Pack's shared well. Returns what `use_block` returns when it opens.
    pub fn open_trade(&mut self, view: orvale_core::villagers::sim::TradeView) -> Option<bool> {
        let same = self.trade.as_ref().is_some_and(|t| t.id == view.id);
        self.station = None;
        self.container_at = None;
        self.banner_at = None;
        self.trade = Some(view);
        self.trade_request = None;
        if !same {
            self.trade_pick = None;
            self.trade_scroll = 0.0;
            self.trade_note = None;
            self.trade_flash = 9.0;
        }
        self.cues.push(orvale_core::sound::Event::TableOpen);
        self.open_station_face()
    }

    /// Counts down a chest's peek and opens its panel when it ends. Returns the chest whose lid should be up now (the
    /// one waiting, or the one showing). Call once a frame.
    pub fn chest_peek_tick(&mut self, dt: f32) -> Option<[i32; 3]> {
        if let Some((cell, left)) = self.chest_peek {
            let left = left - dt;
            if left <= 0.0 || self.pack_open {
                self.chest_peek = None;
                if !self.pack_open {
                    self.open_station_face();
                }
            } else {
                self.chest_peek = Some((cell, left));
            }
            return Some(cell);
        }
        self.open_container()
    }

    /// The chest or furnace the Pack is showing now: its place, or `None` when the Pack shows anything else.
    pub fn open_container(&self) -> Option<orvale_core::containers::Pos> {
        if self.pack_open && self.face == Face::Station && self.station_shown {
            self.container_at
        } else {
            None
        }
    }

    /// Resets the block menu's picks and shows the Station face (the shared well). Returns what `use_block` returns.
    fn open_station_face(&mut self) -> Option<bool> {
        self.station_shown = true;
        self.station_slot = None;
        self.station_other = None;
        self.station_row = 0;
        self.station_book = false;
        self.station_level = 1;
        self.station_note = None;
        if self.pack_open {
            self.set_face(Face::Station);
            None
        } else {
            self.open_face(Face::Station);
            Some(true)
        }
    }

    /// Opens the Pack on `face`. When the Pack is already on screen (open, or still fading out) the face morphs in
    /// place; from closed the Pack rises in already showing that face.
    pub fn open_face(&mut self, face: Face) {
        let on_screen = self.pack_open || !self.pack_motion.hidden();
        self.set_pack_open(true);
        self.set_face(face);
        if !on_screen {
            self.pose_face();
        }
    }

    /// Show the book (`true`) or gear and crafting (`false`) in the open Pack.
    pub fn set_book_open(&mut self, open: bool) {
        self.set_face(if open { Face::Book } else { Face::Gear });
    }

    /// E in Creative mode: opens the Pack on its creative face, turns to it from another face, or closes the Pack when
    /// it is already showing. Returns what `press_pack` returns.
    pub fn press_creative(&mut self) -> Option<bool> {
        self.press_face(Face::Creative)
    }

    /// Opens the Pack on its creative face (or turns to it), with the grid on its current tab.
    pub fn open_creative(&mut self) {
        self.open_face(Face::Creative);
    }

    /// E: opens the Pack on gear and crafting; from another face it turns to gear; with gear showing it closes the
    /// Pack. Returns what the app must do besides: `Some(true)` to take the mouse (Pack opened), `Some(false)` to give
    /// it back (Pack closed), `None` for neither.
    pub fn press_pack(&mut self) -> Option<bool> {
        self.press_face(Face::Gear)
    }

    /// The key for `face`: open the Pack on it, turn to it, or close the Pack when it is the face showing.
    fn press_face(&mut self, face: Face) -> Option<bool> {
        if self.pack_open {
            if self.face == face {
                self.shut_pack();
                Some(false)
            } else {
                self.set_face(face);
                None
            }
        } else {
            self.open_face(face);
            Some(true)
        }
    }

    /// M: opens the Pack on the book, turns to the book from another face, or closes the Pack when the book is
    /// showing. The second value is true when the book must start from its first page.
    pub fn press_book(&mut self) -> (Option<bool>, bool) {
        if self.pack_open && self.face == Face::Book {
            self.shut_pack();
            return (Some(false), false);
        }
        (self.press_face(Face::Book), true)
    }

    /// Closes the Pack and the crafting window. The face stays as it was, so the panel fades out showing it.
    pub fn shut_pack(&mut self) {
        self.set_pack_open(false);
        self.book_open = false;
        self.creative_open = false;
        self.craft_open = false;
        self.craft_t.pose(0.0);
    }

    /// A block was broken at `cell`. The material it gives (if any) lands where it was, with any bonus beside it.
    pub fn broke(&mut self, block: BlockId, cell: [i32; 3], now: f32) {
        // A flat world: everything below the cell is solid.
        self.broke_n(block, cell, 1, 0.0, now, |_, y, _| y < cell[1]);
    }

    /// `broke`, with `count` of the main drop (Mining Fortune can make it more than 1) and `ore_luck`,
    /// the Ore Luck fraction that raises the rare bonus rolls (see `loot::bonus_drop`).
    ///
    /// `solid` tells whether a block cell is solid: the drops fall from the block's centre to the real ground under
    /// the cell (the top of the first solid block below it), however far that is, and never to the cell's own height
    /// in mid-air.
    pub fn broke_n(
        &mut self,
        block: BlockId,
        cell: [i32; 3],
        count: u32,
        ore_luck: f32,
        now: f32,
        solid: impl Fn(i32, i32, i32) -> bool,
    ) {
        let ground = Vec3::new(cell[0] as f32 + 0.5, cell[1] as f32, cell[2] as f32 + 0.5);
        // Each drop pops out of the block's centre and slides to a spot a little off it, picked from the cell so the
        // same break always scatters the same way. A bonus drop (sap, gem dust) goes the other way.
        let h = (cell[0].wrapping_mul(73_856_093)
            ^ cell[1].wrapping_mul(19_349_663)
            ^ cell[2].wrapping_mul(83_492_791)) as u32;
        let angle = (h % 360) as f32 * std::f32::consts::PI / 180.0;
        let mut off = Vec3::new(angle.cos(), 0.0, angle.sin()) * 0.22;
        // A scatter that would end inside the wall beside the block stays in the block's own column.
        let beside = |o: Vec3| {
            solid(
                (ground.x + o.x).floor() as i32,
                cell[1],
                (ground.z + o.z).floor() as i32,
            )
        };
        if beside(off) || beside(-off * 1.4) {
            off = Vec3::ZERO;
        }
        // The ground under a spot: the broken cell itself may still read solid for a frame, so look below it.
        let floor_at = |o: Vec3| {
            let (x, z) = (
                (ground.x + o.x).floor() as i32,
                (ground.z + o.z).floor() as i32,
            );
            let start = if o == Vec3::ZERO {
                cell[1] - 1
            } else {
                cell[1]
            };
            floor_from(x, start, z, &solid)
        };
        let rolled = loot::salted(cell, self.break_nonce);
        let n = if loot::crop_drops(block, cell).is_some() {
            let dropped = loot::main_drop_count(block, rolled, count);
            // The crop's own item only; seeds and bonus drops are separate.
            orvale_core::garden_rules::after_replant(dropped, self.auto_replant)
        } else {
            // A cherry bush is replanted too, taking one of its own cherry.
            orvale_core::garden_rules::after_replant(
                count.max(1),
                self.auto_replant && orvale_core::cherry_bush::is_bush(block),
            )
        };
        if let Some(key) = loot::material_for_block(block, rolled).filter(|_| n > 0) {
            self.spawn_from(
                Stack::Material { key, count: n },
                ground,
                (ground + off).with_y(floor_at(off)),
                now,
            );
        }
        if let Some(key) = loot::bonus_drop(block, rolled, ore_luck) {
            self.spawn_from(
                Stack::Material { key, count: 1 },
                ground,
                (ground - off * 1.4).with_y(floor_at(-off * 1.4)),
                now,
            );
        }
        // Ripe wheat's seeds scatter the other way from its wheat.
        if let Some((key, n)) = loot::seeds_for_block(block, rolled, count)
            .filter(|_| !self.no_seed_drops || orvale_core::cherry_bush::is_bush(block))
        {
            self.spawn_from(
                Stack::Material {
                    key,
                    count: u32::from(n),
                },
                ground,
                (ground - off).with_y(floor_at(-off)),
                now,
            );
        }
    }

    /// Puts an item on the ground at `ground`, sliding out to it from `from` as it lands.
    pub fn spawn_from(&mut self, stack: Stack, from: Vec3, ground: Vec3, now: f32) {
        self.spawn(stack, ground, now);
        if let Some(d) = self.drops.last_mut() {
            d.from = from;
            // A drop from a block above the ground falls to it under gravity before it lands.
            let drop_h = (from.y - ground.y).max(0.0);
            if drop_h > 0.6 {
                d.fall = (2.0 * drop_h / DROP_GRAVITY).sqrt();
                d.pickup_at += d.fall;
            }
        }
    }

    /// Merges resting drops of the same item that lie within `MERGE_RANGE` of each other into one stack, up to the
    /// stack limit. The one that joins slides into the other (`Ghost`) and the other pulses. Gear never merges (each
    /// piece is its own). Checked every `MERGE_EVERY` seconds, not every frame. In a crowd (`CROWD_DROPS`) the reach
    /// widens and a drop that does not fit hands over what does, so fewer drops are left. No item is lost.
    pub fn merge_drops(&mut self, now: f32) {
        if now < self.merge_at {
            return;
        }
        self.merge_at = now + MERGE_EVERY;
        let resting = |d: &Drop| {
            d.flight.is_none()
                && d.ghost.is_none()
                && d.toss.is_none()
                && now - d.born >= SCATTER_TIME.max(d.fall) + 0.2
        };
        // Group the resting material drops by item, in list order, so a pair is only tried within one item.
        let mut groups: std::collections::HashMap<&'static str, Vec<usize>> =
            std::collections::HashMap::new();
        for (i, d) in self.drops.iter().enumerate() {
            if let Stack::Material { key, .. } = d.stack {
                if resting(d) {
                    groups.entry(key).or_default().push(i);
                }
            }
        }
        let crowd = crowd_merge() && groups.values().map(Vec::len).sum::<usize>() > CROWD_DROPS;
        let range = if crowd {
            CROWD_MERGE_RANGE
        } else {
            MERGE_RANGE
        };
        let limit = orvale_core::gameplay::inventory::STACK_LIMIT;
        for list in groups.values() {
            for (a_at, &i) in list.iter().enumerate() {
                if self.drops[i].ghost.is_some() {
                    continue;
                }
                let Stack::Material { key, count } = self.drops[i].stack else {
                    continue;
                };
                for &j in &list[a_at + 1..] {
                    if self.drops[j].ghost.is_some() {
                        continue;
                    }
                    let Stack::Material { count: c2, .. } = self.drops[j].stack else {
                        continue;
                    };
                    let (a, b) = (self.drops[i].ground, self.drops[j].ground);
                    let flat = Vec3::new(a.x - b.x, 0.0, a.z - b.z).length();
                    if flat > range || (a.y - b.y).abs() > MERGE_RISE {
                        continue;
                    }
                    let total = count + c2;
                    if total > limit {
                        if crowd && count < limit {
                            // Fill this one; the other keeps the rest where it lies.
                            self.drops[i].stack = Stack::Material { key, count: limit };
                            self.drops[j].stack = Stack::Material {
                                key,
                                count: total - limit,
                            };
                            self.drops[i].pop = now;
                            break;
                        }
                        continue;
                    }
                    // The older drop (lower index) keeps its place and takes the count.
                    self.drops[i].stack = Stack::Material { key, count: total };
                    self.drops[i].pop = now;
                    self.drops[i].retry_at = self.drops[i].retry_at.max(now + MERGE_TIME);
                    self.drops[j].ghost = Some(Ghost { to: a, start: now });
                    break;
                }
            }
        }
        self.drops
            .retain(|d| d.ghost.is_none_or(|g| now - g.start < MERGE_TIME));
    }

    /// The items on the ground that a save keeps, with the ground under each. A drop that is sliding into another
    /// one is left out: the one it joined keeps the count.
    pub fn saved_drops(&self) -> Vec<(Stack, Vec3)> {
        let mut out: Vec<(Stack, Vec3)> = self
            .drops
            .iter()
            .filter(|d| d.ghost.is_none())
            .map(|d| (d.stack.clone(), d.ground))
            .collect();
        // Overflow has no spot of its own: it is saved on the newest drop, so a quit never deletes it.
        if let Some(at) = out.last().map(|(_, g)| *g) {
            out.extend(self.overflow.iter().map(|s| (s.clone(), at)));
        }
        out
    }

    /// Puts an item on the ground at `ground`.
    pub fn spawn(&mut self, stack: Stack, ground: Vec3, now: f32) {
        self.push(Drop {
            stack,
            ground,
            born: now,
            phase: 0.0,
            flight: None,
            retry_at: 0.0,
            from: ground,
            pop: f32::NEG_INFINITY,
            ghost: None,
            pickup_at: now + PICKUP_DELAY,
            toss: None,
            toss_start: now,
            shadow_y: ground.y,
            fall: 0.0,
        });
    }

    /// Keeps a stack that has no drop to stand in: materials add to the entry of the same key, gear waits as it is.
    fn stash(&mut self, stack: Stack) {
        if let Stack::Material { key, count } = stack {
            if let Some(Stack::Material { count: c, .. }) = self
                .overflow
                .iter_mut()
                .find(|s| matches!(s, Stack::Material { key: k, .. } if *k == key))
            {
                *c = c.saturating_add(count);
                return;
            }
        }
        self.overflow.push(stack);
    }

    /// Items waiting in `overflow`, in blocks of stacks: what the bag cannot take stays for the next call.
    pub fn overflow_count(&self) -> u64 {
        self.overflow
            .iter()
            .map(|s| match s {
                Stack::Material { count, .. } => u64::from(*count),
                Stack::Gear(_) => 1,
            })
            .sum()
    }

    /// Moves the overflow into the bag, a sack first, one stack at a time; what does not fit stays.
    fn flush_overflow(&mut self, profile: &mut Profile) -> bool {
        let mut any = false;
        let mut rest = Vec::new();
        for stack in std::mem::take(&mut self.overflow) {
            match stack {
                Stack::Material { key, mut count } => {
                    count -= orvale_core::gameplay::sack::absorb(profile, key, count);
                    while count > 0 {
                        let chunk = count.min(orvale_core::gameplay::inventory::STACK_LIMIT);
                        if profile.inventory.add_material(key, chunk).is_err() {
                            break;
                        }
                        count -= chunk;
                    }
                    any |= count == 0;
                    if count > 0 {
                        rest.push(Stack::Material { key, count });
                    }
                }
                gear => {
                    if let Err(_) = profile.inventory.add_stack(gear.clone()) {
                        rest.push(gear);
                    } else {
                        any = true;
                    }
                }
            }
        }
        self.overflow = rest;
        any
    }

    /// Adds a drop, keeping at most `DROP_CAP` (the oldest goes first).
    fn push(&mut self, mut d: Drop) {
        if self.drops.len() >= DROP_CAP {
            // The oldest drop leaves the world but not the game: its items wait in `overflow` for the bag.
            let old = self.drops.remove(0);
            if old.ghost.is_none() {
                self.stash(old.stack);
            }
        }
        d.phase = self.drops.len() as f32 * 1.7 + d.ground.x * 0.9 + d.ground.z * 0.6;
        self.drops.push(d);
    }

    /// Throws one unit of bag slot `slot` out of the player's hand along `look` (the unit look direction), as
    /// Minecraft does: it leaves the hand moving forward with a kick up and a little spread, and falls, bounces and
    /// slides under `toss`. `solid` tells whether a block cell is solid. When the hand is inside a block, the item is
    /// set down a step ahead of the feet instead, as a dropped item was before.
    pub fn throw_slot(
        &mut self,
        profile: &mut Profile,
        slot: usize,
        eye: Vec3,
        look: Vec3,
        now: f32,
        solid: impl Fn(i32, i32, i32) -> bool,
        floor: impl Fn(Vec3) -> Vec3,
    ) {
        let Some(stack) = profile.inventory.take_one(slot) else {
            return;
        };
        self.throw_stack(stack, slot, eye, look, now, solid, floor);
    }

    /// Throws the whole stack in bag slot `slot` (Ctrl+Q), as `throw_slot` throws one unit.
    pub fn throw_slot_all(
        &mut self,
        profile: &mut Profile,
        slot: usize,
        eye: Vec3,
        look: Vec3,
        now: f32,
        solid: impl Fn(i32, i32, i32) -> bool,
        floor: impl Fn(Vec3) -> Vec3,
    ) {
        let Some(stack) = profile.inventory.get(slot).cloned() else {
            return;
        };
        profile.inventory.set_slot(slot, None);
        self.throw_stack(stack, slot, eye, look, now, solid, floor);
    }

    /// Launches `stack` (already out of the bag) from the hand along `look`. `slot` only seeds the spread.
    pub fn throw_stack(
        &mut self,
        stack: Stack,
        slot: usize,
        eye: Vec3,
        look: Vec3,
        now: f32,
        solid: impl Fn(i32, i32, i32) -> bool,
        floor: impl Fn(Vec3) -> Vec3,
    ) {
        self.cues.push(orvale_core::sound::Event::ItemDrop);
        let hand = eye - Vec3::Y * TOSS_HAND + look * 0.3;
        let seed = (slot as u32)
            .wrapping_mul(0x9E37_79B1)
            .wrapping_add(now.to_bits());
        let spread = |k: u32| (unit_noise(seed, k) * 2.0 - 1.0) * TOSS_SPREAD;
        let vel = look * TOSS_SPEED + Vec3::new(spread(1), TOSS_LIFT + spread(2) * 0.5, spread(3));
        let origin = [hand.x, hand.y, hand.z];
        match Toss::launch(origin, vel.to_array(), &solid) {
            Some(toss) => {
                let pos = Vec3::from_array(toss.pos);
                self.push(Drop {
                    stack,
                    ground: pos,
                    born: now,
                    phase: 0.0,
                    flight: None,
                    retry_at: 0.0,
                    from: pos,
                    pop: f32::NEG_INFINITY,
                    ghost: None,
                    pickup_at: now + TOSS_PICKUP_DELAY,
                    toss: Some(toss),
                    toss_start: now,
                    shadow_y: pos.y,
                    fall: 0.0,
                });
            }
            None => {
                let feet = eye - Vec3::Y * terrane_core::player::EYE_HEIGHT;
                let step = Vec3::new(look.x, 0.0, look.z).normalize_or_zero() * 1.1;
                self.spawn(stack, floor(feet + step), now);
            }
        }
    }

    /// Advances every thrown item in the air or sliding to `now`, in fixed ticks (`toss::TICK`), so a throw lands in
    /// the same place at any frame rate. A body that comes to rest becomes a plain resting drop.
    pub fn step_tosses(&mut self, now: f32, solid: impl Fn(i32, i32, i32) -> bool) {
        for d in &mut self.drops {
            let Some(toss) = d.toss.as_mut() else {
                continue;
            };
            toss.run(now - d.toss_start, &solid);
            d.ground = Vec3::from_array(toss.pos);
            d.from = d.ground;
            d.shadow_y = floor_below(toss.pos, &solid);
            if toss.done {
                d.toss = None;
                d.born = now - TOSS_SETTLED_AGE;
            }
        }
    }

    /// Moves the drops near the player into the bag. A drop within `ATTRACT_RANGE` flies to the player's centre
    /// along a curve and is taken when it arrives. A full bag turns it away, and it lands again.
    /// Starts every resting drop within `radius` of `at` flying to the player. Returns how many.
    pub fn yank_drops(&mut self, at: Vec3, radius: f32, feet: Vec3, now: f32) -> usize {
        let to = feet + Vec3::Y * (terrane_core::player::HEIGHT * 0.5);
        let mut n = 0;
        for d in &mut self.drops {
            let resting = d.flight.is_none() && d.ghost.is_none() && d.toss.is_none();
            if resting && now >= d.pickup_at && d.ground.distance(at) <= radius {
                d.flight = Some(Flight {
                    from: d.ground + Vec3::Y * HOVER,
                    to,
                    start: now,
                    bend: 0.0,
                });
                n += 1;
            }
        }
        n
    }

    pub fn pick_up(&mut self, profile: &mut Profile, feet: Vec3, now: f32) {
        let centre = feet + Vec3::Y * (terrane_core::player::HEIGHT * 0.5);
        self.merge_drops(now);
        if !self.overflow.is_empty() && now >= self.overflow_at {
            self.overflow_at = now + 0.25;
            self.flush_overflow(profile);
        }
        let mut taken: Vec<([u8; 3], Vec<usize>)> = Vec::new();
        // What each place took this frame, for the pickup streaks.
        let mut took: Vec<(Stack, streak::Dest, u32)> = Vec::new();
        let mut before: Vec<u32> = Vec::new();
        // Drops that start flying in one frame leave a few hundredths apart, so a rich break streams in.
        let mut launched = 0u32;
        let stream = orvale_core::crop_fx::enabled();
        self.drops.retain_mut(|d| {
            // A merged drop is only an animation now; it goes once it has slid into the drop it joined.
            if let Some(g) = d.ghost {
                return now - g.start < MERGE_TIME;
            }
            // A thrown item is in the air or sliding: it is not taken until it rests.
            if now < d.pickup_at || d.toss.is_some() {
                return true;
            }
            if let Some(flight) = d.flight.as_mut() {
                flight.to = centre;
                if now - flight.start < FLY_TIME {
                    return true;
                }
                // A material a sack takes goes into its sack first; only what the sack has no room for reaches the Pack.
                if let Stack::Material { key, count } = &mut d.stack {
                    let moved = orvale_core::gameplay::sack::absorb(profile, key, *count);
                    *count -= moved;
                    if moved > 0 {
                        took.push((Stack::Material { key, count: 1 }, streak::Dest::Sack, moved));
                    }
                    if *count == 0 {
                        taken.push((model::colour(&d.stack), Vec::new()));
                        return false;
                    }
                }
                before.clear();
                before.extend(profile.inventory.slots().iter().map(held));
                if profile.inventory.add_stack(d.stack.clone()).is_ok() {
                    let one = match &d.stack {
                        Stack::Material { key, .. } => Stack::Material { key, count: 1 },
                        gear => gear.clone(),
                    };
                    let mut changed = Vec::new();
                    for (i, slot) in profile.inventory.slots().iter().enumerate() {
                        let n = held(slot).saturating_sub(before[i]);
                        if n > 0 {
                            changed.push(i);
                            // The bag's first slots are the hotbar's.
                            let dest = if i < HOTBAR_SIZE {
                                streak::Dest::Slot(i)
                            } else {
                                streak::Dest::Bag
                            };
                            took.push((one.clone(), dest, n));
                        }
                    }
                    taken.push((model::colour(&d.stack), changed));
                    return false;
                }
                d.flight = None;
                d.retry_at = now + RETRY_DELAY;
                return true;
            }
            if now < d.retry_at {
                return true;
            }
            let dx = d.ground.x - feet.x;
            let dz = d.ground.z - feet.z;
            let dy = d.ground.y - feet.y;
            let range = attract_range(self.pickup_extra);
            // No line-of-sight test: a drop behind a wall or under a floor is still taken. Height reach grows with range.
            let near = dx * dx + dz * dz <= range * range && dy.abs() <= range.max(2.0);
            if near {
                d.flight = Some(Flight {
                    from: d.ground + Vec3::Y * HOVER,
                    to: centre,
                    start: now
                        + if stream {
                            (launched as f32 * STREAM_GAP).min(STREAM_MAX)
                        } else {
                            0.0
                        },
                    bend: if stream {
                        STREAM_BEND * d.phase.sin()
                    } else {
                        0.0
                    },
                });
                launched += 1;
            }
            true
        });
        // With the burst on, a slot pops when its icons land, not when the item arrives.
        let burst = self.streak_cap() > 0;
        for (rgb, changed) in taken {
            self.picked_up(rgb, if burst { &[] } else { &changed }, centre, now);
        }
        for (stack, dest, n) in took {
            let rgb = orvale_core::gameplay::rarity::of(&stack).colour();
            self.streaks.add(&stack, rgb, dest, n, now);
        }
    }

    /// The most burst icons allowed on screen now.
    fn streak_cap(&self) -> usize {
        if streak::enabled() {
            usize::from(self.pickup_icons.min(streak::MAX_ICONS))
        } else {
            0
        }
    }

    /// Runs and draws the pickup streaks: the count beside the crosshair and the icons flying to the hotbar slot, the
    /// bag button or the sack button that took the items. A slot pops as icons land in it.
    pub fn show_streaks(&mut self, ctx: &Context, now: f32) {
        // The Pack covers the hotbar, and the items are in it to see.
        if self.pack_open {
            self.streaks.clear();
            return;
        }
        let now = self.streak_clock.unwrap_or(now);
        let cap = self.streak_cap();
        let mut landed = Vec::new();
        self.streaks.update(now, cap, &mut landed);
        if crate::gpu_ab::ui_timing() {
            self.streak_timer.frame(self.streaks.live());
        }
        for (dest, rgb) in landed {
            let streak::Dest::Slot(k) = dest else {
                continue;
            };
            let slot = Slot::Hotbar(k);
            // A stream of landings would hold the pop at its first frame, so one pop plays half through first.
            let fresh = |(s, age): &(Slot, f32)| *s == slot && *age < POP_TIME * 0.5;
            if !self.pops.iter().any(fresh) {
                self.pops.retain(|(s, _)| *s != slot);
                self.pops.push((slot, 0.0));
            }
            if !self.bursts.iter().any(|(s, _, _)| *s == slot) {
                self.bursts.push((slot, 0.0, rgb));
            }
        }
        let screen = ctx.content_rect();
        let bar = hotbar_rect(screen).shrink2(vec2(18.0, hotbar::PANEL_PAD_Y));
        let button = |id: &str| {
            ctx.data(|d| d.get_temp::<Rect>(Id::new(id)))
                .unwrap_or_else(|| {
                    Rect::from_center_size(
                        screen.right_bottom() - vec2(60.0, 60.0),
                        vec2(34.0, 34.0),
                    )
                })
        };
        self.streaks.paint(
            ctx,
            now,
            cap,
            |dest| match dest {
                streak::Dest::Slot(k) => hotbar::cell_rect(bar, k, 0.0, 0.0),
                streak::Dest::Bag => button(streak::BAG_RECT),
                streak::Dest::Sack => button(streak::SACK_RECT),
            },
            |stack| model::texture(ctx, stack).id(),
        );
    }

    /// Adds this frame's drops to the actor frame: each the item's own model spinning, hovering and bobbing, with a
    /// rim in its rarity colour and a halo and ground pool in its own colour, seen from `eye` looking along `fwd`.
    ///
    /// Culling: a drop farther than `DRAW_RANGE`, or behind the camera, is skipped, and only the `DRAW_CAP` nearest
    /// are drawn. Detail falls with distance (`model::Detail`): the halo and pool go first, then the rim, and far off a
    /// few glowing boxes stand in for the model. Each item's mesh is built once and kept (`model::drop_mesh`).
    pub fn draw_drops(&self, frame: &mut Frame, now: f32, eye: Vec3, fwd: Vec3) {
        let mut shown: Vec<(f32, usize)> = Vec::with_capacity(self.drops.len());
        for (i, d) in self.drops.iter().enumerate() {
            let to = d.ground - eye;
            let dist = to.length();
            if dist > DRAW_RANGE {
                continue;
            }
            // Behind the camera: the view is about 70 degrees across, so anything more than about 60 degrees off the
            // view line is off screen. Near drops are always kept, since their models reach into view.
            if dist > 2.5 && to.dot(fwd) < 0.45 * dist {
                continue;
            }
            shown.push((dist, i));
        }
        let lod = drop_lod();
        let cap = if lod { DRAW_CAP_LOD } else { DRAW_CAP };
        if shown.len() > cap {
            shown.select_nth_unstable_by(cap, |a, b| a.0.total_cmp(&b.0));
            shown.truncate(cap);
        }
        if lod && shown.len() > DETAIL_BUDGET {
            shown.select_nth_unstable_by(DETAIL_BUDGET, |a, b| a.0.total_cmp(&b.0));
        }
        for (rank, (dist, i)) in shown.into_iter().enumerate() {
            // Past the budget (the partition above puts the nearest first) a drop is a stand-in whatever its distance.
            let far_rank = lod && rank >= DETAIL_BUDGET;
            let d = &self.drops[i];
            let bob = (now * 2.4 + d.phase).sin();
            // A slow, shallow bob (0.05 blocks) around the hover, so a resting item floats rather than jumps.
            let hover = HOVER + 0.05 * bob;
            let spin = now * 1.8 + d.phase;
            let age = now - d.born;
            // A thrown item is drawn where its flight is between the last two ticks, not at the tick itself.
            let flying = d
                .toss
                .map(|t| Vec3::from_array(t.shown(now - d.toss_start)));
            // A new drop falls onto its hover and bounces there (`landing_height`), sliding out from where it came
            // from; a flying drop follows its curve; a merged one slides into the drop it joined, shrinking.
            let slide = smoothstep(0.0, 1.0, age / SCATTER_TIME);
            let mut rest = d.from.lerp(d.ground, slide);
            // A drop from a block above the ground falls under gravity, not along a straight slide.
            if d.fall > 0.0 {
                rest.y = (d.from.y - 0.5 * DROP_GRAVITY * age * age).max(d.ground.y);
            }
            let (base, mut scale) = match (d.ghost, d.flight) {
                (Some(g), _) => {
                    let t = smoothstep(0.0, 1.0, (now - g.start) / MERGE_TIME);
                    let p = (d.ground + Vec3::Y * hover).lerp(g.to + Vec3::Y * hover, t);
                    (p, 1.0 - 0.7 * t)
                }
                (None, Some(f)) => (f.position(now), f.scale(now)),
                // A thrown item is drawn at its flight, with no landing bounce; a dropped one bounces on landing.
                (None, None) if flying.is_some() => {
                    let at = flying.unwrap_or(d.ground);
                    (at + Vec3::Y * hover, 1.0)
                }
                (None, None) => (rest + Vec3::Y * (hover + landing_height(age - d.fall)), 1.0),
            };
            // The drop that took in another swells and settles back.
            let p = (now - d.pop) / MERGE_POP_TIME;
            if (0.0..1.0).contains(&p) {
                scale *= 1.0 + 0.28 * (p * std::f32::consts::PI).sin() * (1.0 - p);
            }
            let detail = if far_rank {
                model::Detail::Speck
            } else if dist <= FULL_RANGE {
                model::Detail::Full
            } else if dist <= NEAR_RANGE {
                model::Detail::Near
            } else {
                model::Detail::Far
            };
            let mut shadow = None;
            let mut fade = 1.0;
            if detail != model::Detail::Far && detail != model::Detail::Speck {
                // The shadow lies on the real ground under the item, never at the item's own height: it fades out
                // over the first 1.5 blocks the item is above that ground and is gone higher up. A resting item
                // is always on the ground, so its shadow is full.
                let height = (base.y - hover - d.shadow_y).max(0.0);
                shadow = Some(Vec3::new(base.x, d.shadow_y, base.z));
                fade = shadow_fade(height);
                if fade > 0.0 {
                    let fall = 1.0 / (1.0 + height * 0.6);
                    let radius = (0.22 - 0.03 * (hover - 0.5)) * fall.max(0.35);
                    frame.blob(shadow.unwrap_or(d.ground), radius, 0.4 * fall * fade);
                }
            }
            let copies = match d.stack {
                Stack::Material { count, .. } if count >= 16 => 3,
                Stack::Material { count, .. } if count >= 2 => 2,
                _ => 1,
            };
            let mesh = model::drop_mesh(&d.stack);
            let pool = shadow.unwrap_or(rest);
            model::draw_drop(
                frame, &mesh, base, spin, scale, copies, eye, pool, fade, detail,
            );
        }
    }
}

/// How many items a slot holds.
fn held(slot: &Option<Stack>) -> u32 {
    match slot {
        Some(Stack::Material { count, .. }) => *count,
        Some(Stack::Gear(_)) => 1,
        None => 0,
    }
}

/// Each resting item glints once every this many seconds (shifted by its phase so a row does not flash together).
const GLINT_EVERY: f32 = 3.4;
/// Glints are only thrown for drops this close, in blocks.
const GLINT_RANGE: f32 = 14.0;
/// Resting height of the glint above the ground, matching the drop's hover.
const GLINT_LIFT: f32 = 0.62;

impl Hud {
    /// Called for a drop just taken into the bag: plays the chime for its place in the chain, queues the sparks at the
    /// player's centre in the item's colour `rgb`, and bumps each hotbar key in `changed` (the keys that gained).
    pub fn picked_up(&mut self, rgb: [u8; 3], changed: &[usize], centre: Vec3, now: f32) {
        let step = self.chain.next(now);
        self.cues.push(orvale_core::pickup_fx::cue(step));
        self.pickup_bursts.push((centre.to_array(), rgb, step));
        for &i in changed {
            // The bag's first keys are the hotbar's; the rest are Pack slots. Both pop, and both throw the burst.
            let slot = if i < HOTBAR_SIZE {
                Slot::Hotbar(i)
            } else {
                Slot::Bag(i)
            };
            self.pops.retain(|(s, _)| *s != slot);
            self.pops.push((slot, 0.0));
            self.bursts.retain(|(s, _, _)| *s != slot);
            self.bursts.push((slot, 0.0, rgb));
        }
    }

    /// Throws a glint on each resting drop near `eye` as its glint time comes round. Time between `self.glint_seen`
    /// and `now` is covered, so no frame rate skips one. Thrown, flying and merging drops do not glint.
    pub fn glints(&mut self, pool: &mut terrane_core::particles::Pool, now: f32, eye: Vec3) {
        let from = self.glint_seen;
        self.glint_seen = now;
        if !from.is_finite() || now - from > 1.0 {
            return;
        }
        for d in &self.drops {
            if d.toss.is_some() || d.flight.is_some() || d.ghost.is_some() || now - d.born < 1.0 {
                continue;
            }
            if (d.ground - eye).length_squared() > GLINT_RANGE * GLINT_RANGE {
                continue;
            }
            let at = |t: f32| ((t + d.phase * GLINT_EVERY) / GLINT_EVERY).floor();
            if at(now) > at(from) {
                let hover = HOVER + 0.05 * (now * 2.4 + d.phase).sin() + (GLINT_LIFT - HOVER);
                let spot =
                    d.ground + Vec3::new(0.1 * d.phase.cos(), hover + 0.12, 0.1 * d.phase.sin());
                orvale_core::pickup_fx::glint(pool, spot.to_array());
            }
        }
    }
}

/// The colour of a rarity, as egui wants it.
pub fn colour(rgb: Rgb) -> Color32 {
    look::color(rgb)
}

/// Marcellus at `size`, for names and labels.
pub fn display(size: f32) -> FontId {
    look::display_font(size)
}

/// Spectral at `size`, for counts and body text.
pub fn body(size: f32) -> FontId {
    FontId::new(size, FontFamily::Proportional)
}

/// Spectral Bold at `size`, for the `&l` tag in tagged text.
pub fn body_bold(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name("bold".into()))
}

/// Chakra Petch at `size`, for tooltip body text.
pub fn tip_body(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name("tip".into()))
}

/// Chakra Petch SemiBold at `size`, for emphasis in tooltips.
pub fn tip_bold(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name("tip-bold".into()))
}

/// Paints one slot: its well, its item (icon, count and rarity border), the selection ring, and its key number.
pub fn paint_slot(
    p: &Painter,
    r: Rect,
    stack: Option<&Stack>,
    selected: bool,
    key: Option<usize>,
    hovered: bool,
) {
    paint_slot_scaled(p, r, stack, selected, key, hovered, 1.0);
}

/// `paint_slot`, with the icon drawn at `scale` (1 is full size). A slot that has just received a stack pops in
/// with a scale below 1 that grows back to 1 (see `pop_scale`).
pub fn paint_slot_scaled(
    p: &Painter,
    r: Rect,
    stack: Option<&Stack>,
    selected: bool,
    key: Option<usize>,
    hovered: bool,
    scale: f32,
) {
    // The same beveled plate as the hotbar: one drawing for every slot, so the Pack and the bar always match. A hovered
    // slot rises a little and brightens; the selected one gets the gold ticks and the inset outline.
    let look = hotbar_look();
    let r = if hovered {
        r.translate(vec2(0.0, -SLOT_HOVER_RISE))
    } else {
        r
    };
    let cell = hotbar::Cell {
        selected,
        hovered,
        key,
        edge: stack.and_then(rarity_edge),
        edge_alpha: 1.0,
        look: &look,
    };
    hotbar::paint_cell(p, r, &cell, |p, r, sel| {
        if let Some(stack) = stack {
            let pick = if sel { 0.08 } else { 0.0 };
            paint_stack(p, r, stack, scale * (1.0 + pick));
        }
    });
    if selected {
        hotbar::paint_outline(p, r, &look);
    }
}

/// How far a hovered Pack slot rises, in points.
const SLOT_HOVER_RISE: f32 = 2.0;

/// A stack held by click, drawn at `at` as its bare icon and count (no plate), so the slot beneath still shows through.
pub fn paint_held_stack(p: &Painter, at: Pos2, stack: &Stack) {
    paint_stack(
        p,
        Rect::from_center_size(at, vec2(BAR_SLOT, BAR_SLOT)),
        stack,
        1.0,
    );
}

/// An item's icon and its stack count, centred in a bag or hotbar cell. The icon has a hard shadow and a dark
/// outline; `scale` sizes it (1 is full size).
fn paint_stack(p: &Painter, r: Rect, stack: &Stack, scale: f32) {
    // The icon is centred in its cell, with a hard shadow and a dark outline.
    let icon = Rect::from_center_size(r.center() - vec2(0.0, 1.0), vec2(32.0, 32.0) * scale);
    model::paint_icon(p, icon.expand(2.0 * scale), stack);
    if let Stack::Material { count, .. } = stack {
        if *count > 1 {
            // The count sits on whole pixels and inside the slot's bottom-right corner.
            look::paint_digits(
                p,
                r.right_bottom() + vec2(-4.0, -2.0),
                Align2::RIGHT_BOTTOM,
                &count.to_string(),
                14.0,
                colour(theme::CREAM),
            );
        }
    }
}

/// The hotbar's cell size, gap and lift, from `hotbar`. The bar and the chat's layout both read them, so the chat can
/// keep clear of the bar.
pub use hotbar::{
    set_preview as set_rarity_preview, RarityLook, BAR_GAP, BAR_LIFT, BAR_SLOT, HALO_REACH,
    RARITY_LOOK, RARITY_LOOKS,
};
/// The bar's keys and the bag's hotbar must be the same size.
const _: () = assert!(hotbar::KEYS == HOTBAR_SIZE);

/// Where the hotbar's glass panel sits on the screen: centred along the bottom, with the same margin above and below its
/// cells. The chat keeps clear of this rectangle.
pub fn hotbar_rect(screen: Rect) -> Rect {
    let width = hotbar::bar_width() + 2.0 * 18.0;
    let bottom = screen.bottom() - BAR_LIFT;
    Rect::from_min_max(
        pos2(
            screen.center().x - width / 2.0,
            screen.bottom() - hotbar::PANEL_RISE,
        ),
        pos2(screen.center().x + width / 2.0, bottom),
    )
}

/// The bar's colours, from the game's palette.
fn hotbar_look() -> hotbar::Look {
    hotbar::Look {
        shade: theme::SHADE,
        panel: theme::PANEL,
        panel_hi: theme::PANEL_HI,
        haze: theme::HAZE,
        night: theme::NIGHT,
        rule: theme::RULE,
        stroke: theme::STROKE,
        glow: theme::GLOW,
        ember: theme::EMBER,
        muted: theme::MUTED,
    }
}

/// The rarity edge a stack's cell gets: its rarity's colour, unless the stack is common.
fn rarity_edge(stack: &Stack) -> Option<Rgb> {
    let rar = rarity::of(stack);
    (rar != Rarity::Common).then(|| rar.colour())
}

/// The hotbar along the bottom of the screen. The selected key is lit and lifted at once; only the frame slides to it.
/// The bar stays up while the Pack is open, and then its cells are drop targets and tooltips.
pub fn show_hotbar(ctx: &Context, hud: &mut Hud, profile: &Profile) {
    let tray = hud.pack_open;
    let pointer = ctx.input(|i| i.pointer.latest_pos());
    let dt = ctx.input(|i| i.stable_dt).min(1.0 / 30.0);
    let selected = profile.hotbar.selected();
    let look = hotbar_look();
    egui::Area::new(Id::unique("hud_hotbar"))
        .anchor(
            Align2::CENTER_BOTTOM,
            [0.0, -(BAR_LIFT + hotbar::PANEL_PAD_Y)],
        )
        .interactable(false)
        .fade_in(false)
        .show(ctx, |ui| {
            let (bar, _) = ui.allocate_exact_size(
                vec2(hotbar::bar_width(), hotbar::bar_height()),
                Sense::hover(),
            );
            let p = ui.painter().clone();
            hotbar::back_panel(ui.ctx(), &p, bar, &look);
            let hovered = if tray {
                pointer.and_then(|q| {
                    (0..HOTBAR_SIZE).find(|&k| hotbar::cell_rect(bar, k, 0.0, 0.0).contains(q))
                })
            } else {
                None
            };
            if hud.hotbar_motion.step(dt, selected, hovered) {
                ui.ctx().request_repaint();
            }
            for k in 0..HOTBAR_SIZE {
                let is_selected = k == selected;
                let r = hotbar::cell_rect(
                    bar,
                    k,
                    hud.hotbar_motion.lift(k),
                    hud.hotbar_motion.hover(k),
                );
                let slot = Slot::Hotbar(k);
                let stack = profile
                    .hotbar
                    .binding(k)
                    .and_then(|s| profile.inventory.get(s));
                hud.slots.push((slot, r));
                let shown = if hides(hud, profile, slot) {
                    None
                } else {
                    stack
                };
                let scale = pop_scale(hud, slot);
                let cell = hotbar::Cell {
                    selected: is_selected,
                    hovered: hovered == Some(k),
                    key: Some(k + 1),
                    edge: shown.and_then(rarity_edge),
                    edge_alpha: 1.0,
                    look: &look,
                };
                hotbar::paint_cell(&p, r, &cell, |p, r, sel| {
                    if let Some(stack) = shown {
                        let pick = if sel { 0.08 } else { 0.0 };
                        paint_stack(p, r, stack, scale * (1.0 + pick));
                        cooldown_shade(p, r, stack, &hud.cooldowns);
                    }
                });
                paint_burst(hud, &p, Slot::Hotbar(k), r);
                if hovered == Some(k) {
                    if let Some(stack) = stack {
                        hud.tip = Some(stack.clone());
                    }
                }
            }
            // The sliding frame is drawn last, so it stays visible over the cells it passes.
            hotbar::paint_frame(&p, bar, hud.hotbar_motion.slide(), &look);
        });
}

/// The side of a food diamond's bounding square, in points.
const MEAL_SIZE: f32 = 64.0;
/// The space between food diamonds, in points.
const MEAL_GAP: f32 = 6.0;

/// Where the food diamonds sit: a row in the top right, just left of the minimap (`Hud::map_rect`, its frame and plate),
/// the first beside the map and the rest toward the screen's middle, level with the map's top. Without a minimap the
/// row ends where the map would start. The diamond for food `k` is the returned rectangle's square.
pub fn meal_rect(screen: Rect, map: Option<Rect>, k: usize) -> Rect {
    let (left, top) = map.map_or((screen.right() - 16.0 - 200.0, screen.top() + 16.0), |m| {
        (m.left(), m.top())
    });
    let x = left - 14.0 - MEAL_SIZE - k as f32 * (MEAL_SIZE + MEAL_GAP);
    Rect::from_min_size(pos2(x, top + 10.0), vec2(MEAL_SIZE, MEAL_SIZE))
}

/// The four corners of the diamond (a square on its point) that fills `r`.
fn diamond(r: Rect) -> Vec<Pos2> {
    vec![
        r.center_top(),
        r.right_center(),
        r.center_bottom(),
        r.left_center(),
    ]
}

/// The foods eaten and still running, as diamonds beside the hotbar (16 Dec 2026): the hotbar's plate colours
/// and bevel line, the food's icon, a shade that sinks as the time runs out, and the time left under it. Hovering one
/// (with the Pack open) shows the food's own tooltip.
pub fn show_meals(ctx: &Context, hud: &mut Hud, profile: &Profile) {
    let active = profile.meals.active();
    if active.is_empty() {
        return;
    }
    let screen = ctx.content_rect();
    let pointer = ctx.input(|i| i.pointer.latest_pos());
    egui::Area::new(Id::unique("hud_meals"))
        .fixed_pos(pos2(0.0, 0.0))
        .interactable(false)
        .fade_in(false)
        .order(egui::Order::Foreground)
        .show(ctx, |ui| {
            let p = ui.painter().clone();
            for (k, a) in active.iter().enumerate() {
                let r = meal_rect(screen, hud.map_rect, k);
                let low = a.left < 30.0;
                // A food about to end blinks its rim.
                let blink = low && (ctx.input(|i| i.time) * 3.0).fract() < 0.5;
                p.add(egui::Shape::convex_polygon(
                    diamond(r),
                    colour_a(theme::SHADE, 215),
                    egui::Stroke::new(
                        2.0,
                        if blink {
                            colour(theme::EMBER)
                        } else {
                            colour(theme::STROKE)
                        },
                    ),
                ));
                p.add(egui::Shape::convex_polygon(
                    diamond(r.shrink(5.0)),
                    Color32::TRANSPARENT,
                    egui::Stroke::new(1.0, colour(theme::RULE)),
                ));
                // The time gone sinks from the top: the shade covers the share already used.
                let used = 1.0 - a.fraction();
                if used > 0.0 {
                    let clip =
                        Rect::from_min_max(r.min, pos2(r.max.x, r.min.y + r.height() * used));
                    p.with_clip_rect(clip).add(egui::Shape::convex_polygon(
                        diamond(r.shrink(6.0)),
                        colour_a(theme::NIGHT, 170),
                        egui::Stroke::NONE,
                    ));
                }
                let stack = Stack::Material {
                    key: a.key,
                    count: 1,
                };
                model::paint_icon(
                    &p,
                    Rect::from_center_size(r.center(), vec2(32.0, 32.0)).expand(2.0),
                    &stack,
                );
                look::paint_digits(
                    &p,
                    pos2(r.center().x, r.bottom() + 1.0),
                    Align2::CENTER_TOP,
                    &orvale_core::food::clock_text(a.left),
                    13.0,
                    colour(if low { theme::EMBER } else { theme::CREAM }),
                );
                if pointer.is_some_and(|q| in_diamond(r, q)) {
                    hud.tip = Some(stack.clone());
                }
            }
        });
}

/// Whether `q` is inside the diamond that fills `r`.
fn in_diamond(r: Rect, q: Pos2) -> bool {
    let d = q - r.center();
    d.x.abs() / (r.width() / 2.0) + d.y.abs() / (r.height() / 2.0) <= 1.0
}

/// A palette colour at an alpha.
fn colour_a(rgb: Rgb, alpha: u8) -> Color32 {
    Color32::from_rgba_unmultiplied(rgb[0], rgb[1], rgb[2], alpha)
}

/// An item still on an ability cooldown: its cell shaded from the bottom in the blue-purple shade (never black) by
/// the share of the cooldown left, as Minecraft shades an ender pearl.
fn cooldown_shade(p: &Painter, r: Rect, stack: &Stack, cooldowns: &[(&'static str, f32)]) {
    let Stack::Gear(g) = stack else {
        return;
    };
    let Some(&(_, left)) = cooldowns.iter().find(|(k, _)| *k == g.item) else {
        return;
    };
    if left <= 0.0 {
        return;
    }
    let inner = r.shrink(3.0);
    let top = inner.max.y - inner.height() * left.clamp(0.0, 1.0);
    let shade = orvale_core::theme::SHADE;
    p.rect_filled(
        Rect::from_min_max(pos2(inner.min.x, top), inner.max),
        0.0,
        Color32::from_rgba_unmultiplied(shade[0], shade[1], shade[2], 150),
    );
}

/// The hotbar drawn under the glass while the Pack is open. It is blurred with the rest of the screen, so it draws the
/// cells only. It takes no drops: the Pack's own hotbar row does.
pub fn hotbar_under(ctx: &Context, profile: &Profile) {
    let look = hotbar_look();
    let selected = profile.hotbar.selected();
    egui::Area::new(Id::unique("hud_hotbar"))
        .anchor(
            Align2::CENTER_BOTTOM,
            [0.0, -(BAR_LIFT + hotbar::PANEL_PAD_Y)],
        )
        .interactable(false)
        .fade_in(false)
        .show(ctx, |ui| {
            let (bar, _) = ui.allocate_exact_size(
                vec2(hotbar::bar_width(), hotbar::bar_height()),
                Sense::hover(),
            );
            let p = ui.painter();
            for k in 0..HOTBAR_SIZE {
                let is_selected = k == selected;
                let lift = if is_selected { hotbar::LIFT } else { 0.0 };
                let r = hotbar::cell_rect(bar, k, lift, 0.0);
                let stack = profile
                    .hotbar
                    .binding(k)
                    .and_then(|s| profile.inventory.get(s));
                let cell = hotbar::Cell {
                    selected: is_selected,
                    hovered: false,
                    key: Some(k + 1),
                    edge: stack.and_then(rarity_edge),
                    edge_alpha: 1.0,
                    look: &look,
                };
                hotbar::paint_cell(p, r, &cell, |p, r, _| {
                    if let Some(stack) = stack {
                        paint_stack(p, r, stack, 1.0);
                    }
                });
            }
        });
}

/// Holds a hotbar capture's frame mid-move, for the `hud_hotbar_slide` preset: the selection is key 6 and the frame is
/// held between keys 3 and 4, so the shot shows a slot switch in progress.
pub fn hotbar_capture_pose(hud: &mut Hud, profile: &mut Profile, name: &str) {
    if name == "hud_hotbar_slide" {
        profile.hotbar.select(5);
        hud.hotbar_motion.pose(2.4);
    }
}

/// Where the pointer sits for a `hud_look_*` capture, as fractions of the screen. Only the capture presets use it: a
/// real pointer is read from the window.
pub fn demo_look(name: &str) -> Option<[f32; 2]> {
    Some(match name {
        "hud_look_head" => [0.42, 0.27],
        "hud_look_left" => [0.04, 0.5],
        "hud_look_right" => [0.96, 0.5],
        "hud_look_up" => [0.42, 0.03],
        "hud_look_down" => [0.42, 0.97],
        _ => return None,
    })
}

/// A soft glow in `rgb` along the four edges of `screen`, fading to clear toward the middle, at `k` (0 to 1) of its
/// full strength. Drawn under every panel, so it never hides the HUD.
pub(crate) fn edge_glow(ctx: &Context, screen: egui::Rect, rgb: [u8; 3], k: f32, add: bool) {
    use egui::Color32;
    let a = (k.clamp(0.0, 1.0).powf(1.5) * 120.0) as u8;
    let painter = ctx.layer_painter(egui::LayerId::new(
        egui::Order::Middle,
        egui::Id::new("edge_glow"),
    ));
    if add {
        // Warm over any ground: a deeper ember tint mixed in first pulls green toward orange, then the colour is
        // added as light (premultiplied, zero alpha), so the edge glows rather than greying.
        let tint = Color32::from_rgba_unmultiplied(0xE0, 0x5A, 0x28, (a as u16 * 3 / 5) as u8);
        painter.add(edge_mesh(screen, tint));
        let m = |c: u8| (c as u16 * a as u16 / 255) as u8;
        painter.add(edge_mesh(
            screen,
            Color32::from_rgba_premultiplied(m(rgb[0]), m(rgb[1]), m(rgb[2]), 0),
        ));
    } else {
        painter.add(edge_mesh(
            screen,
            Color32::from_rgba_unmultiplied(rgb[0], rgb[1], rgb[2], a),
        ));
    }
}

/// Four quads from the edges of `screen` (in `edge`) to a band 16% of its short side inward (clear).
fn edge_mesh(screen: egui::Rect, edge: egui::Color32) -> egui::epaint::Mesh {
    let w = screen.width().min(screen.height()) * 0.16;
    let (o, i) = (screen, screen.shrink(w));
    let outer = [
        o.left_top(),
        o.right_top(),
        o.right_bottom(),
        o.left_bottom(),
    ];
    let inner = [
        i.left_top(),
        i.right_top(),
        i.right_bottom(),
        i.left_bottom(),
    ];
    let mut mesh = egui::epaint::Mesh::default();
    for k in 0..4 {
        mesh.colored_vertex(outer[k], edge);
        mesh.colored_vertex(inner[k], egui::Color32::TRANSPARENT);
    }
    for k in 0..4u32 {
        let n = (k + 1) % 4;
        mesh.add_triangle(k * 2, n * 2, n * 2 + 1);
        mesh.add_triangle(k * 2, n * 2 + 1, k * 2 + 1);
    }
    mesh
}

/// Everything the HUD draws this frame: the hotbar, and the Pack above it while the Pack is open. The Pack's
/// buttons change the profile directly (select, bind, equip, craft); the app reads `hud.pack_open` to know the
/// mouse is free.
/// The game's book, as the Pack calls it: draw it in the room `BookFrame` gives and say what the player asked for.
pub type BookDraw<'a> =
    &'a dyn Fn(&Context, crate::game::BookFrame, &mut Hud, &mut Profile) -> crate::game::BookAct;
/// The game's creative face, drawn into its well of the Pack (see `BookFrame`, which it shares with the book).
pub type CreativeDraw<'a> = &'a dyn Fn(&Context, crate::game::BookFrame, &mut Hud, &mut Profile);

pub fn show(
    ctx: &Context,
    hud: &mut Hud,
    profile: &mut Profile,
    book: BookDraw,
    creative: CreativeDraw,
) {
    let screen = ctx.content_rect();
    hud.pointer = match hud.demo_pointer {
        Some([fx, fy]) => Some(egui::pos2(
            screen.min.x + fx * screen.width(),
            screen.min.y + fy * screen.height(),
        )),
        None => ctx.input(|i| i.pointer.hover_pos()),
    };
    hud.screen = Some(screen);
    hud.preview_rect = None;
    hud.slots.clear();
    hud.tip = None;
    hud.tip_at = None;
    arm_demo(hud, profile, screen);
    if !hud.under_glass {
        show_hotbar(ctx, hud, profile);
        show_meals(ctx, hud, profile);
        // Health and mana are the app's Vitals; mana is spent by sword abilities and comes back over time.
        use orvale_core::stats::{colour as stat_colour, totals, Stat};
        let t = totals(profile);
        let max = orvale_core::health::max_health(&t);
        let (health, defence, mana) = (
            hud.vitals.hp.clamp(0.0, max),
            t.get(Stat::Defense),
            t.get(Stat::Intelligence).max(0.0),
        );
        health::show(
            ctx,
            hotbar_rect(screen),
            health::Bar {
                current: health,
                max,
                icon: Stat::Health.icon(),
                fill: stat_colour(Stat::Health),
                fill_hi: [0xF0, 0x7A, 0x6A],
                fill_lo: [0x9A, 0x20, 0x22],
                trough: [0x2A, 0x08, 0x0C],
                flash: hud.vitals.flash,
            },
            health::Counter {
                value: defence,
                icon: Stat::Defense.icon(),
                colour: stat_colour(Stat::Defense),
            },
            health::Bar {
                current: hud.vitals.mana(mana),
                max: mana,
                icon: Stat::Intelligence.icon(),
                fill: [0x2E, 0xC4, 0xCC],
                fill_hi: [0x9A, 0xF6, 0xFA],
                fill_lo: [0x1A, 0x80, 0x8C],
                trough: [0x0E, 0x2A, 0x33],
                flash: 0.0,
            },
            &hotbar_look(),
        );
        // Breath shows only while it is not full.
        let breath_max = orvale_core::health::max_breath(&t);
        let breath = hud.vitals.air(breath_max);
        if breath < breath_max {
            health::show_breath(
                ctx,
                stack::breath(hotbar_rect(screen)),
                health::Bar {
                    // Rounded up, so the label reads 0 only when the air is really gone.
                    current: breath.ceil(),
                    max: breath_max,
                    icon: Stat::Respiration.icon(),
                    fill: [0x6C, 0x9C, 0xF0],
                    fill_hi: [0xC4, 0xDA, 0xFF],
                    fill_lo: [0x3A, 0x5C, 0xAC],
                    trough: [0x10, 0x1A, 0x38],
                    flash: 0.0,
                },
                &hotbar_look(),
            );
        }
        let dt = ctx.input(|i| i.stable_dt).min(1.0 / 30.0);
        xp::show(
            ctx,
            hud,
            profile.xp.level(),
            profile.xp.fill(),
            hotbar_rect(screen),
            &hotbar_look(),
            dt,
        );
    }
    if std::env::var_os("TERRANE_DAMAGE_LAB").is_some() {
        let p = ctx.layer_painter(egui::LayerId::new(
            egui::Order::Foreground,
            egui::Id::unique("damage_lab"),
        ));
        crate::damage_num::lab(&p, screen, Some(orvale_core::glyphs::glyph("E007")));
    }
    // The damage label: the health lost in the latest hit, rising from the bar and fading.
    if hud.vitals.label > 0.0
        && hud.vitals.label_age < orvale_core::health::LABEL_TIME
        && !hud.under_glass
    {
        let t = (hud.vitals.label_age / orvale_core::health::LABEL_TIME).clamp(0.0, 1.0);
        let bar = health::row_rects(hotbar_rect(screen))[0];
        let p = ctx.layer_painter(egui::LayerId::new(
            egui::Order::Foreground,
            egui::Id::unique("damage_label"),
        ));
        crate::damage_num::paint(
            &p,
            egui::pos2(bar.center().x, bar.top() - 14.0),
            screen.height(),
            &crate::damage_num::Number {
                text: &format!("-{:.0}", hud.vitals.label),
                kind: crate::damage_num::Kind::Hurt,
                age: t,
                seed: hud.vitals.label as u32,
                life: orvale_core::health::LABEL_TIME,
                far: false,
                icon: None,
            },
        );
    }
    // A sleep darkens the whole screen, HUD and all, into the night shade, with a quiet line on how to get up.
    if hud.sleep_fade > 0.0 || !hud.sleep_hint.is_empty() {
        let p = ctx.layer_painter(egui::LayerId::new(
            egui::Order::Foreground,
            egui::Id::unique("sleep_fade"),
        ));
        let [r, g, b] = hud.sleep_shade;
        let a = (hud.sleep_fade.clamp(0.0, 1.0) * 255.0) as u8;
        p.rect_filled(
            screen,
            0.0,
            egui::Color32::from_rgba_unmultiplied(r, g, b, a),
        );
        if !hud.sleep_hint.is_empty() {
            let shown = (1.0 - hud.sleep_fade * 0.6).clamp(0.0, 1.0);
            p.text(
                egui::pos2(screen.center().x, screen.bottom() - 156.0),
                egui::Align2::CENTER_BOTTOM,
                hud.sleep_hint,
                egui::FontId::proportional(16.0),
                egui::Color32::from_rgba_unmultiplied(0xF2, 0xE6, 0xCC, (shown * 220.0) as u8),
            );
        }
    }
    // The Pack plays its open and close motion, so it is drawn while that runs, not only while it is open.
    let dt = ctx.input(|i| i.stable_dt).min(1.0 / 30.0);
    hud.step_pack_motion(dt);
    hud.creative_turn.step(dt);
    // The grid's scroll eases toward its target: about a tenth of the gap per frame at 60 fps.
    let k = (dt * 14.0).min(1.0);
    hud.creative_scroll_pos += (hud.creative_scroll as f32 - hud.creative_scroll_pos) * k;
    if (hud.creative_scroll as f32 - hud.creative_scroll_pos).abs() > 0.001 {
        ctx.request_repaint();
    }
    if hud.pack_motion.moving() || hud.face_moving() || hud.creative_turn.moving() {
        ctx.request_repaint();
    }
    // The Pack plays its open and close, so it is drawn while that runs. Its faces (gear, book, creative) are wells
    // of the one panel.
    if hud.pack_open || hud.pack_motion.moving() {
        pack::show(ctx, hud, profile, book, creative);
    }
    update(ctx, hud, profile);
    if matches!(hud.demo, Some(Demo::TipBar)) {
        let at = pack::bag_centre(ctx.content_rect(), 3) + vec2(22.0, 18.0);
        show_label_tip(
            ctx,
            &LabelTip {
                title: "Coal",
                title_rgb: [0xFF, 0xAA, 0x00],
                key: None,
                lines: &["&7Mined from stone and ore veins."],
                accent: [0xFF, 0xAA, 0x00],
                bar: Some(TipBar {
                    label: Some("Milestone VIII"),
                    have: 52_704,
                    need: 100_000,
                    rgb: [0xFF, 0xAA, 0x00],
                    percent: true,
                    footer: Some("Click to view!"),
                    second: None,
                    second_rgb: None,
                    heading: None,
                }),
            },
            at,
        );
    }
    // The tooltip follows the pointer, or the demo's place for a capture. None while a drag carries its stack.
    if let (Some(stack), None) = (hud.tip.take(), hud.drag.as_ref()) {
        let at = hud
            .tip_at
            .take()
            .or_else(|| ctx.input(|i| i.pointer.latest_pos()));
        if let Some(at) = at {
            if hud.tip_sample {
                show_sample_tip(ctx, &stack, at, Some(profile));
            } else {
                show_tip(ctx, &stack, at, Some(profile));
            }
        }
    }
}

// ---- Dragging and tooltips: the drawing (the rules are in orvale_core::gameplay::slots and tip) ----

/// Seconds the ghost takes to come off its slot.
const LIFT_TIME: f32 = 0.14;
/// Seconds the lift takes to settle back to flat once the ghost lands or returns.
const SETTLE_TIME: f32 = 0.2;
/// Seconds an arriving slot takes to pop in.
pub const POP_TIME: f32 = 0.26;
/// The most a ghost can lean, in radians, and how far a sideways speed (points per second) leans it. Slight.
const TILT_MAX: f32 = 0.14;
const TILT_PER_SPEED: f32 = 0.00035;
/// Spring stiffness (per second squared) and damping ratio for each phase. Stiff and near critical: the ghost keeps
/// tight to the pointer and snaps into its slot with no wobble.
const CARRY_K: f32 = 1500.0;
const CARRY_ZETA: f32 = 0.95;
const LAND_K: f32 = 2400.0;
const LAND_ZETA: f32 = 0.9;
const RETURN_K: f32 = 2000.0;
const RETURN_ZETA: f32 = 0.9;
/// The lean spring: firm, so the tilt follows the motion and settles at once.
const TILT_K: f32 = 700.0;
const TILT_ZETA: f32 = 0.85;
/// Within this many points, and this slow, a landing or return is done.
const ARRIVE_DIST: f32 = 0.6;
const ARRIVE_SPEED: f32 = 12.0;

/// Where a drag is in its life.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Phase {
    /// The ghost is leaving its slot.
    Lift,
    /// The ghost follows the pointer.
    Carry,
    /// Released on a slot that took the stack: the ghost is flying into it.
    Land(Slot),
    /// Released where it cannot go: the ghost is flying back to its slot.
    Return,
}

/// One drag in progress. The stack is a copy: the inventory keeps its own until the drop is accepted.
#[derive(Clone, Debug)]
pub struct Drag {
    pub from: Slot,
    pub stack: Stack,
    /// Where the ghost started (its slot's centre), in egui points.
    pub origin: Vec2,
    /// The ghost's centre, and its velocity.
    pub pos: Vec2,
    pub vel: Vec2,
    /// Lean in radians, and its velocity.
    pub tilt: f32,
    pub tilt_vel: f32,
    /// How far off the slot the ghost is: 0 flat, 1 fully lifted.
    pub lift: f32,
    /// Where the spring pulls the ghost: the pointer while held, a slot's centre once released.
    pub goal: Vec2,
    pub phase: Phase,
    /// Seconds since the phase began.
    pub t: f32,
    /// Picked up by a click, not a drag: the stack has left its slot and stays on the pointer until clicks place it.
    pub held: bool,
}

/// A demo drag or tooltip for a capture, set by the capture script and started once the Pack is drawn.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Demo {
    /// The axe leaving bag slot 4, held over slot 13 and leaning.
    Carry,
    /// The tooltip of the gem dust in bag slot 3.
    Tip,
    /// The tooltip of the reforged axe in bag slot 4: tier, action and prefix tags.
    TipGear,
    /// The tooltip of the stone pickaxe in bag slot 6: a break tool's speed on its blocks.
    TipTool,
    /// The tooltip of a prefixed sword in bag slot 4: the reforge's attribute row, with its rarity.
    TipPrefix,
    /// The tooltip of the prefixed piece in bag slot 5 (the `hud_tip_prefix_helmet` capture).
    TipPrefixHelmet,
    /// The tooltip of the prefixed piece in bag slot 6 (the `hud_tip_prefix_tool` capture).
    TipPrefixTool,
    /// The tooltip of the prefixed piece in bag slot 7 (the `hud_tip_prefix_cloak` capture).
    TipPrefixCloak,
    /// The tooltip of the Glow Steel helmet in bag slot 6: its set, its piece stat and the set bonus.
    TipArmour,
    /// The tooltip of the Azure Sword in bag slot 4: its rarity, its kind and its stat rows.
    TipSword,
    /// The Azure Chestplate in bag slot 4: the longest kind name and a two-piece set section.
    TipChest,
    /// The sample tooltip (six stat lines with breakdowns) on the axe in bag slot 4.
    TipStats,
    /// The Verdant helmet in bag slot 6: a set row whose name and value must not run together.
    TipVerdant,
    TipColourful,
    TipColourfulCarpet,
    /// An ingredient block (bag slot 6) and an ingredient resource (slot 7): the yellow MATERIAL label.
    TipMaterial,
    TipMaterialDust,
    /// A leaf block (slot 10) and a fern (slot 11): the green NATURE pill on a block.
    TipNature,
    /// An iron knife (slot 12): a TOOL, one to a slot.
    TipKnife,
    /// A label tooltip carrying a gold progress bar (and a second one, filled to the brim).
    TipBar,
}

/// Whether a slot is drawn empty because a drag is taking its stack (or, while a drop lands, the target's).
pub fn hides(hud: &Hud, profile: &Profile, slot: Slot) -> bool {
    let Some(d) = &hud.drag else { return false };
    // A click-held stack has already left its slot (one item, or all of it), so the slot shows what is left.
    if d.held {
        return false;
    }
    let bag = slots::bag_of(slot, profile);
    let same_bag = |s: Slot| bag.is_some() && bag == slots::bag_of(s, profile);
    if slot == d.from || same_bag(d.from) {
        return true;
    }
    match d.phase {
        Phase::Land(to) => slot == to || same_bag(to),
        _ => false,
    }
}

/// The pop scale of a slot's icon: 0.72 grows to 1 with a small overshoot after it arrives; 1 when it is not popping.
pub fn pop_scale(hud: &Hud, slot: Slot) -> f32 {
    hud.pops
        .iter()
        .find(|(s, _)| *s == slot)
        .map_or(1.0, |(_, age)| {
            let t = (age / POP_TIME).clamp(0.0, 1.0);
            0.72 + 0.28 * motion::out_back(t)
        })
}

/// The pickup burst over `slot`, if one is still going (see `icon_fx::burst`). It draws over the slot's own painting.
fn paint_burst(hud: &Hud, p: &Painter, slot: Slot, r: Rect) {
    if !icon_fx::enabled() {
        return;
    }
    if let Some((_, age, rgb)) = hud.bursts.iter().find(|(s, _, _)| *s == slot) {
        let seed = match slot {
            Slot::Hotbar(i) | Slot::Bag(i) => 977 * (i as u64 + 1),
            _ => 1,
        };
        icon_fx::burst(p, r.center(), *rgb, *age, seed);
    }
}

/// Paints one slot in the Pack or on the hotbar. It records the slot's rectangle for drops, draws it empty while a
/// drag takes its stack, pops it in when a drop lands, and keeps its stack for a tooltip when the pointer is on it.
#[allow(clippy::too_many_arguments)]
pub fn paint(
    hud: &mut Hud,
    profile: &Profile,
    p: &Painter,
    r: Rect,
    slot: Slot,
    stack: Option<&Stack>,
    selected: bool,
    num: Option<usize>,
    hovered: bool,
) {
    hud.slots.push((slot, r));
    let shown = if hides(hud, profile, slot) {
        None
    } else {
        stack
    };
    let scale = pop_scale(hud, slot);
    paint_slot_scaled(p, r, shown, selected, num, hovered, scale);
    paint_burst(hud, p, slot, r);
    if hovered && hud.drag.is_none() {
        if let Some(stack) = stack {
            hud.tip = Some(stack.clone());
        }
    }
}

/// Starts a drag from `from` when its slot's response has just begun a drag. The ghost starts over the slot.
pub fn start(ctx: &Context, hud: &mut Hud, profile: &Profile, from: Slot, rect: Rect) {
    if hud.drag.is_some() {
        return;
    }
    let Some(stack) = slots::source_stack(&hud.grid, profile, from) else {
        return;
    };
    hud.drag = Some(new_drag(ctx, from, stack, rect, false));
    hud.tip = None;
}

/// A drag carrying `stack` from `from`, with the ghost over the slot's rectangle.
fn new_drag(ctx: &Context, from: Slot, stack: Stack, rect: Rect, held: bool) -> Drag {
    let pointer = ctx
        .input(|i| i.pointer.latest_pos())
        .unwrap_or(rect.center());
    Drag {
        from,
        stack,
        origin: rect.center().to_vec2(),
        pos: rect.center().to_vec2(),
        vel: Vec2::ZERO,
        tilt: 0.0,
        tilt_vel: 0.0,
        lift: 0.0,
        goal: pointer.to_vec2(),
        phase: Phase::Lift,
        t: 0.0,
        held,
    }
}

/// How many of `item` the player has across the bag, the crafting cells and a stack held on the pointer. A script
/// check uses it to see that nothing was lost or copied.
impl Hud {
    pub fn owned(&self, profile: &Profile, item: &str) -> u32 {
        let in_cells: u32 = self
            .grid
            .iter()
            .flatten()
            .filter(|(k, _)| *k == item)
            .map(|(_, c)| *c)
            .sum();
        // Only a stack held by click has left the bag. A dragged stack is a ghost: its move was applied at the release,
        // so while it flies into its slot the items are already counted in the bag or the cells.
        let held = match self.drag.as_ref().filter(|d| d.held).map(|d| &d.stack) {
            Some(Stack::Material { key, count }) if *key == item => *count,
            _ => 0,
        };
        profile.inventory.count(item) + in_cells + held
    }
}

/// Whether a stack is held by click (on the pointer, from an earlier click).
pub fn hand_held(hud: &Hud) -> bool {
    hud.drag.as_ref().is_some_and(|d| d.held)
}

/// A click on `slot` with the Pack open. With a stack held by click, places it: all of it, or one item when `one`
/// is set (the right click). With the hand empty, picks the slot's stack up: all of it, or one item. Returns true
/// when the click was taken. Returns false for an empty slot with an empty hand, or a crafting cell with nothing to
/// place, so the caller can do what a click on it did before. A dragged stack takes no clicks.
pub fn hand_click(
    ctx: &Context,
    hud: &mut Hud,
    profile: &mut Profile,
    slot: Slot,
    rect: Rect,
    one: bool,
) -> bool {
    // A stack taken from the creative grid is held outside every slot; any slot of the Pack takes it (the creative
    // grid is a face of the Pack now, so its bag and hotbar are the Pack's own).
    if hud.creative_hand.is_some() && hud.drag.is_none() {
        let mut hand = hud.creative_hand.take();
        let placed = slots::place_held(&mut hud.grid, profile, &mut hand, slot, one);
        hud.creative_hand = hand;
        if placed {
            hud.pops.push((slot, 0.0));
            hud.cues.push(orvale_core::sound::Event::SlotClick);
        }
        return true;
    }
    if let Some(mut d) = hud.drag.take() {
        if !d.held {
            // A drag that has been dropped (flying into its slot, or back to where it came from) is only a ghost: its
            // move was applied at the release. A click then settles it at once and acts as a click on a free hand, so a
            // quick second click is never swallowed by the animation. A drag still being carried keeps the click.
            if matches!(d.phase, Phase::Land(_) | Phase::Return) {
                return hand_click(ctx, hud, profile, slot, rect, one);
            }
            hud.drag = Some(d);
            return true;
        }
        let mut hand = Some(d.stack.clone());
        let placed = slots::place_held(&mut hud.grid, profile, &mut hand, slot, one);
        if let Some(stack) = hand {
            d.stack = stack;
            hud.drag = Some(d);
        }
        if placed {
            hud.pops.push((slot, 0.0));
            hud.cues.push(orvale_core::sound::Event::SlotClick);
        }
        return true;
    }
    let Some(stack) = slots::pick(&mut hud.grid, profile, slot, one) else {
        return false;
    };
    hud.drag = Some(new_drag(ctx, slot, stack, rect, true));
    hud.tip = None;
    hud.cues.push(orvale_core::sound::Event::SlotClick);
    true
}

/// A click on `slot` while the creative window is open. A stack taken from the creative grid is placed on the slot
/// (one item when `one`). Otherwise this is the Pack's hand click: it places a stack held by click, or takes one.
pub fn creative_click(
    ctx: &Context,
    hud: &mut Hud,
    profile: &mut Profile,
    slot: Slot,
    rect: Rect,
    one: bool,
) -> bool {
    let Some(stack) = hud.creative_hand.take() else {
        return hand_click(ctx, hud, profile, slot, rect, one);
    };
    let mut hand = Some(stack);
    let placed = slots::place_held(&mut hud.grid, profile, &mut hand, slot, one);
    hud.creative_hand = hand;
    if placed {
        hud.pops.push((slot, 0.0));
        hud.cues.push(orvale_core::sound::Event::SlotClick);
    }
    true
}

/// Shift-click in Creative mode clears a bag or hotbar slot: the stack is thrown away at once, as the creative
/// trash does. Returns true when the click was taken this way. Survival never clears on shift.
pub fn shift_clear(ctx: &Context, hud: &mut Hud, profile: &mut Profile, slot: Slot) -> bool {
    let shift = hud.shift_held || ctx.input(|i| i.modifiers.shift);
    if !hud.creative_mode || !shift || hud.drag.is_some() {
        return false;
    }
    slots::discard(profile, slot)
}

/// Shift-click on a bag slot that holds gear puts it on, as a right click does: the piece goes to the slot it fits,
/// and whatever it replaces goes back to this bag slot. Returns true when the piece was put on. A stack that does not
/// fit any slot (a material, or a tool with no tool slot) returns false, so the click falls through as before.
pub fn shift_equip(ctx: &Context, hud: &mut Hud, profile: &mut Profile, bag: usize) -> bool {
    let shift = hud.shift_held || ctx.input(|i| i.modifiers.shift);
    if !shift || hud.drag.is_some() || !matches!(profile.inventory.get(bag), Some(Stack::Gear(_))) {
        return false;
    }
    let worn = profile.equip(bag).is_ok();
    if worn {
        hud.cues.push(orvale_core::sound::Event::Equip);
    }
    worn
}

/// Shift-click in the Pack, Minecraft's way. Gear goes on (`shift_equip`); any other stack moves between the hotbar and
/// the storage rows; a stack in a crafting cell or a worn slot goes back to the bag. The crafting grid is never the
/// target. Returns true when the click was taken (even if nothing had room), so it does not also select or pick up.
pub fn shift_click(ctx: &Context, hud: &mut Hud, profile: &mut Profile, slot: Slot) -> bool {
    let shift = hud.shift_held || ctx.input(|i| i.modifiers.shift);
    if !shift || hud.drag.is_some() {
        return false;
    }
    if pouch_shift(ctx, hud, profile, slot) {
        return true;
    }
    // With a chest or furnace open, a material in the bag goes into it (the rules are `containers`): the click is
    // taken even when nothing fits, so it does not also shuffle the stack between the hotbar and the bag.
    if let (Some(at), Slot::Bag(_) | Slot::Hotbar(_)) = (hud.open_container(), slot) {
        if let Some(a) = slots::bag_of(slot, profile) {
            if matches!(profile.inventory.get(a), Some(Stack::Material { .. })) {
                let moved = hud
                    .containers
                    .get_mut(&at)
                    .map_or(0, |c| c.shift_from_bag(&mut profile.inventory, a));
                if moved > 0 {
                    hud.cues.push(orvale_core::sound::Event::SlotClick);
                    hud.pops.push((slot, 0.0));
                }
                return true;
            }
        }
    }
    // With the anvil or enchanting table showing, shift-click on a piece of gear in the bag picks it for the
    // table (as a click in "Your gear" does) instead of wearing it. A hotbar piece still moves to the bag.
    if let (Some(st), Slot::Bag(_)) = (hud.station, slot) {
        use orvale_core::gameplay::station::{self as stn, Station};
        if hud.pack_open
            && hud.face == Face::Station
            && hud.station_shown
            && matches!(st, Station::Anvil | Station::EnchantingTable)
        {
            if let Some(a) = slots::bag_of(slot, profile) {
                if stn::gear_in(&profile.inventory, a).is_some() {
                    let merges = st == Station::Anvil
                        && hud.station_slot.is_some_and(|t| {
                            t != a && stn::merge_quote(&profile.inventory, t, a).is_some()
                        });
                    if hud.station_other == Some(a) {
                        hud.station_other = None;
                    } else if merges {
                        hud.station_other = Some(a);
                    } else {
                        hud.station_slot = if hud.station_slot == Some(a) {
                            None
                        } else {
                            Some(a)
                        };
                        hud.station_other = None;
                        hud.station_row = 0;
                        hud.station_level = 1;
                    }
                    hud.station_note = None;
                    hud.cues.push(orvale_core::sound::Event::SlotClick);
                    return true;
                }
            }
        }
    }
    // With a chest, furnace or trade menu open, gear is not worn by a shift-click (it would vanish from the bag unseen).
    let trading = hud.pack_open && hud.station_shown && hud.trade.is_some();
    if hud.open_container().is_none() && !trading {
        if let Some(a) = slots::bag_of(slot, profile) {
            if shift_equip(ctx, hud, profile, a) {
                return true;
            }
        }
    }
    // Creative shift-click clears the slot instead (`shift_clear`).
    if hud.creative_mode && matches!(slot, Slot::Bag(_) | Slot::Hotbar(_)) {
        return false;
    }
    let had = slots::source_stack(&hud.grid, profile, slot).is_some();
    if slots::shift_move(&mut hud.grid, profile, slot) {
        hud.cues.push(orvale_core::sound::Event::SlotClick);
        hud.pops.push((slot, 0.0));
    }
    had
}

/// Shift-click with the talisman pouch open: a talisman in the bag flies into the pouch, and one in the pouch flies back
/// to the first free bag slot. Returns true when the click was taken this way. Anything else (a material, or the pouch
/// closed) returns false, so the click falls through to the Pack's own shift-click.
fn pouch_shift(ctx: &Context, hud: &mut Hud, profile: &mut Profile, slot: Slot) -> bool {
    let Some(pouch) = hud.pouch_seen else {
        return false;
    };
    // Where the slot is drawn in the Pack. The HUD's own hotbar under the glass registers the same `Slot::Hotbar`
    // first, so the last match is the Pack's cell (a flight from the first one started at the bottom of the screen).
    let from_rect = hud
        .slots
        .iter()
        .rev()
        .find(|(s, _)| *s == slot)
        .map(|(_, r)| *r);
    match slot {
        Slot::Bag(_) | Slot::Hotbar(_) => {
            let Some(stack) = slots::source_stack(&hud.grid, profile, slot) else {
                return false;
            };
            if !slots::pouch_takes(profile, &stack) {
                // A piece of the pouch's kind with the pouch full stays put (it does not jump rows instead), and the
                // pouch says it is full.
                let kind = matches!(&stack, Stack::Gear(g) if profile.pouch_accepts(g));
                if kind {
                    hud.pouch_refused = Some(ctx.input(|i| i.time));
                }
                return kind;
            }
            let Some(at) = slots::to_pouch(profile, slot) else {
                return false;
            };
            fly(
                ctx,
                hud,
                slot,
                stack,
                from_rect.unwrap_or(pouch),
                Slot::PouchItem(at),
                pouch,
            );
            hud.cues.push(orvale_core::sound::Event::SlotClick);
            true
        }
        Slot::PouchItem(i) => {
            let Some(stack) = slots::source_stack(&hud.grid, profile, slot) else {
                return false;
            };
            let Some(b) = slots::from_pouch(profile, i) else {
                hud.pouch_refused = Some(ctx.input(|i| i.time));
                return true;
            };
            // The bag slot it went to, as drawn this frame (the hotbar's key slot when it is bound there). The Pack's
            // slots are drawn after the HUD's own hotbar under the glass, so the last match is the one in the Pack.
            let target = hud
                .slots
                .iter()
                .rev()
                .find(|(s, _)| {
                    matches!(s, Slot::Bag(_) | Slot::Hotbar(_))
                        && slots::bag_of(*s, profile) == Some(b)
                })
                .copied();
            if let Some((to, r)) = target {
                // The ghost comes from the pouch as a whole, so no talisman left in it is hidden while it flies.
                fly(
                    ctx,
                    hud,
                    Slot::Pouch,
                    stack,
                    from_rect.unwrap_or(pouch),
                    to,
                    r,
                );
            }
            hud.cues.push(orvale_core::sound::Event::SlotClick);
            true
        }
        _ => false,
    }
}

/// A ghost of `stack` flying from `from_rect` into `to` at `to_rect`, as a drop that has landed. The move is already
/// made; the ghost only shows where the stack went. A drag already flying is settled first.
fn fly(
    ctx: &Context,
    hud: &mut Hud,
    from: Slot,
    stack: Stack,
    from_rect: Rect,
    to: Slot,
    to_rect: Rect,
) {
    let mut d = new_drag(ctx, from, stack, from_rect, false);
    d.lift = 1.0;
    d.phase = Phase::Land(to);
    d.goal = to_rect.center().to_vec2();
    // A small kick upwards so the flight arcs rather than sliding in a straight line.
    d.vel = vec2(0.0, -260.0);
    hud.drag = Some(d);
    hud.tip = None;
}

/// While a talisman flies into the pouch, where it lands: `Land(PouchItem(i))`. The pouch page calls this with each
/// talisman's rectangle as it draws, so the ghost aims for the talisman's sorted place (which slides as others move).
pub fn pouch_aim(hud: &mut Hud, i: usize, rect: Rect) {
    if let Some(d) = hud.drag.as_mut() {
        if d.phase == Phase::Land(Slot::PouchItem(i)) {
            d.goal = rect.center().to_vec2();
        }
    }
}

/// Whether this frame's pointer release puts the stack down. Only a dragged stack is put down by the release; a stack
/// held by click is put down by the next click on a slot (see `hand_click`), so a release does not touch it.
pub fn takes_release(d: &Drag, released: bool) -> bool {
    released && !d.held
}

/// What a release (the end of a drag, or the click that puts a held stack down) does to `d`. `target` is the slot
/// under the pointer and its rectangle; `accepts` makes the move and says whether the slot took the stack. A slot that
/// takes it sends the ghost flying into it; anything else sends it back to where it came from.
pub fn release(
    d: &mut Drag,
    target: Option<(Slot, Rect)>,
    accepts: impl FnOnce(Slot, Slot) -> bool,
) {
    let landed = target.filter(|(to, _)| accepts(d.from, *to));
    match landed {
        Some((to, r)) => {
            d.phase = Phase::Land(to);
            d.goal = r.center().to_vec2();
        }
        None => {
            d.phase = Phase::Return;
            d.goal = d.origin;
        }
    }
    d.t = 0.0;
}

/// A demo for a capture: sets up the drag or tooltip the capture asked for, once the slots are known.
/// Sets the demo tooltip for the stack in bag slot `bag`, placed beside that slot.
fn show_demo_tip(hud: &mut Hud, profile: &Profile, screen: Rect, bag: usize) {
    if let Some(stack) = profile.inventory.get(bag).cloned() {
        hud.tip = Some(stack);
        hud.tip_at = Some(pack::bag_centre(screen, bag) + vec2(22.0, 18.0));
    }
}

/// Fills bag slots 5 to 13 with the nine break tools (a pickaxe, axe and shovel at each of three tiers), and holds
/// the wood pickaxe on hotbar key 1. Only the `hud_tools` and `hud_tip_tool` captures call this.
pub fn tools_demo(hud: &mut Hud, profile: &mut Profile) {
    const TOOLS: [&str; 9] = [
        "orvale:wood_pickaxe",
        "orvale:stone_pickaxe",
        "orvale:iron_pickaxe",
        "orvale:wood_axe",
        "orvale:stone_axe",
        "orvale:iron_axe",
        "orvale:wood_shovel",
        "orvale:stone_shovel",
        "orvale:iron_shovel",
    ];
    for key in TOOLS {
        let _ = profile.inventory.add_gear(Gear::new(key));
    }
    profile.hotbar.bind(0, 5);
    profile.hotbar.select(0);
    hud.selected = 5;
}

/// Fills the bag with one helmet of each ore-chain armour set (tiers 2 to 8), with the Glow Steel helmet in bag slot 6 for the `hud_tip_armour` capture. Only that capture calls this.
pub fn armour_demo(hud: &mut Hud, profile: &mut Profile) {
    const PIECES: [&str; 6] = [
        "orvale:slate_helmet",
        "orvale:forgeplate_helmet",
        "orvale:sunbrass_helmet",
        "orvale:azure_helmet",
        "orvale:rime_helmet",
        "orvale:verdant_helmet",
    ];
    for key in PIECES {
        let _ = profile.inventory.add_gear(Gear::new(key));
    }
    // The shot's piece sits in bag slot 6, where the tooltip demo looks.
    profile
        .inventory
        .set_slot(6, Some(Stack::Gear(Gear::new("orvale:glow_steel_helmet"))));
    profile.hotbar.bind(0, 5);
    profile.hotbar.select(0);
    hud.selected = 5;
}

/// Puts the Azure Sword in bag slot 4, where the sword tooltip demo looks.
pub fn sword_demo(profile: &mut Profile) {
    profile
        .inventory
        .set_slot(4, Some(Stack::Gear(Gear::new("orvale:azure_sword"))));
}

/// Fills bag slots 4 to 8 with prefixed gear, one per category: a sword (slot 4, shown), a helmet, a break tool, an
/// accessory and a press tool. Only the `hud_tip_prefix` capture calls this.
pub fn prefix_demo(profile: &mut Profile) {
    let pieces = [
        ("orvale:azure_sword", "orvale:cinder"),
        ("orvale:forgeplate_helmet", "orvale:hearty"),
        ("orvale:iron_pickaxe", "orvale:cragged"),
        ("orvale:hearth_cloak", "orvale:dusk"),
        ("orvale:oak_axe", "orvale:wildwood"),
    ];
    for (slot, (item, prefix)) in pieces.into_iter().enumerate() {
        let mut gear = Gear::new(item);
        gear.prefix = Some(prefix);
        profile
            .inventory
            .set_slot(4 + slot, Some(Stack::Gear(gear)));
    }
}

/// The books the book captures show: an empty one, one of each enchant kind, and a high Normal one.
fn book_demo_set() -> Vec<Gear> {
    use orvale_core::gameplay::book::book_with;
    let mut empty = Gear::new(orvale_core::gameplay::book::KEY);
    empty.enchants.clear();
    vec![
        empty,
        book_with("orvale:keenedge", 2),
        book_with("orvale:keenedge", 5),
        book_with("orvale:keenedge", 6),
        book_with("orvale:kingsbane", 2),
        book_with("orvale:bloodpact", 2),
        book_with("orvale:finesse", 3),
        book_with("orvale:sanctum", 4),
    ]
}

/// Books in the bag for the `hud_tip_enchant_book` capture: a Gilded one in bag slot 4 (under the tooltip's hover) and
/// a Normal one in slot 5.
pub fn book_demo(profile: &mut Profile) {
    let books = book_demo_set();
    profile
        .inventory
        .set_slot(4, Some(Stack::Gear(books[4].clone())));
    profile
        .inventory
        .set_slot(5, Some(Stack::Gear(books[3].clone())));
}

/// Enchanted gear for the `hud_tip_enchant` captures: a sword with seven enchants (one past the table cap, one at it,
/// one Gilded) in bag slot 4, and a helmet with five (one Pact) in slot 5.
pub fn enchant_demo(profile: &mut Profile) {
    use orvale_core::gameplay::enchant::{sort, Enchantment};
    let pieces: [(&'static str, &[(&'static str, u8)]); 2] = [
        (
            "orvale:azure_sword",
            &[
                ("orvale:keenedge", 6),
                ("orvale:bloodletter", 5),
                ("orvale:truesight", 2),
                ("orvale:flurry", 3),
                ("orvale:siphon", 1),
                ("orvale:longarm", 1),
                ("orvale:kingsbane", 2),
            ],
        ),
        (
            "orvale:forgeplate_helmet",
            &[
                ("orvale:bulwark", 6),
                ("orvale:vigor", 4),
                ("orvale:lorekeeper", 2),
                ("orvale:deepbreath", 3),
                ("orvale:stonebound", 1),
            ],
        ),
    ];
    for (slot, (item, list)) in pieces.into_iter().enumerate() {
        let mut gear = Gear::new(item);
        gear.enchants = list
            .iter()
            .map(|&(key, level)| Enchantment { key, level })
            .collect();
        sort(&mut gear);
        profile
            .inventory
            .set_slot(4 + slot, Some(Stack::Gear(gear)));
    }
}

/// Puts one item for the `hud_tip_rich_<kind>` captures in bag slot 4, where the tooltip demo looks: a companion at
/// level 18 (`pet`), a reforged pickaxe (`reforge`), a rank 2 talisman (`talisman`), a bed (`bed`), wool (`wool`), a
/// station (`crafting`, `anvil`, `table`), or a Glow Steel helmet with 1 to 4 pieces of its set worn (`set1`..`set4`).
pub fn rich_demo(profile: &mut Profile, kind: &str) {
    use orvale_core::gameplay::item::Armour;
    let slot = |profile: &mut Profile, s: Stack| profile.inventory.set_slot(4, Some(s));
    let block = |key: &'static str| Stack::Material { key, count: 1 };
    match kind {
        "pet" => {
            let owl = Gear::new("orvale:cairn_owl");
            let _ = profile.companions.insert(owl.clone());
            profile.companions.set_xp(
                "orvale:cairn_owl",
                orvale_core::gameplay::companion::xp_for(
                    18,
                    orvale_core::gameplay::rarity::Rarity::Legendary,
                ) + 4000,
            );
            profile.companions.set_active("orvale:cairn_owl");
            slot(profile, Stack::Gear(owl));
        }
        "reforge" => {
            let mut g = Gear::new("orvale:iron_pickaxe");
            g.prefix = Some("orvale:cragged");
            slot(profile, Stack::Gear(g));
        }
        "talisman" => {
            if let Some(t) = orvale_core::gameplay::talisman::ALL
                .iter()
                .find(|t| t.rank == 2)
            {
                slot(profile, Stack::Gear(Gear::new(t.key)));
            }
        }
        "bed" => slot(profile, block("red_bed")),
        "wool" => slot(profile, block("red_wool")),
        "crafting" => slot(profile, block("crafting_table")),
        "anvil" => slot(profile, block("anvil")),
        "table" => slot(profile, block("enchanting_table")),
        k if k.starts_with("set") => {
            let n: usize = k[3..].parse().unwrap_or(1);
            let pieces = [
                (Armour::Helmet, "orvale:glow_steel_helmet"),
                (Armour::Chestplate, "orvale:glow_steel_chestplate"),
                (Armour::Leggings, "orvale:glow_steel_leggings"),
                (Armour::Boots, "orvale:glow_steel_boots"),
            ];
            for (piece, key) in pieces.into_iter().take(n) {
                profile.equipment.armour[piece.index()] = Some(Gear::new(key));
            }
            slot(profile, Stack::Gear(Gear::new("orvale:glow_steel_helmet")));
        }
        _ => {}
    }
}

/// Puts the Azure Chestplate in bag slot 4: the longest kind name, and its set section.
pub fn chest_demo(profile: &mut Profile) {
    profile
        .inventory
        .set_slot(4, Some(Stack::Gear(Gear::new("orvale:azure_chestplate"))));
}

/// Puts the Verdant helmet in bag slot 6, where its set section is measured.
pub fn verdant_demo(profile: &mut Profile) {
    profile
        .inventory
        .set_slot(6, Some(Stack::Gear(Gear::new("orvale:verdant_helmet"))));
}

/// Puts a log (a BLOCK that is an ingredient) in bag slot 6 and barley seeds (a MATERIAL nothing crafts with) in slot 7.
pub fn material_demo(profile: &mut Profile) {
    for (slot, key) in [
        (6, "orvale:oak_log"),
        (7, "orvale:barley_seeds"),
        (8, "orvale:red_bed"),
        (9, "orvale:pink_carpet"),
        (10, "leaf_meadow"),
        (11, "fern"),
        (12, "orvale:iron_knife"),
    ] {
        profile
            .inventory
            .set_slot(slot, Some(Stack::Material { key, count: 8 }));
    }
}

/// Clears the bag and fills it with one set of items for an icon sheet: `hud_icons_ore` shows the ore chain's
/// ingots and pickaxes (tiers 3 to 8), `hud_icons_armour` every armour piece from wood to tier 8, `hud_icons_hoe`
/// every hoe from wood to tier 8, `hud_icons_drops` every creature drop.
pub fn icons_demo(profile: &mut Profile, preset: &str) {
    use orvale_core::gameplay::data;
    use orvale_core::gameplay::item::Layer;
    use terrane_core::registry::Tool;
    const ORE: [&str; 13] = [
        "orvale:iron_bars",
        "orvale:gold_bars",
        "orvale:sunbrass_ingot",
        "orvale:azure_steel_ingot",
        "orvale:glow_steel_ingot",
        "orvale:rime_diamond_ingot",
        "orvale:verdant_ingot",
        "orvale:iron_pickaxe",
        "orvale:sunbrass_pickaxe",
        "orvale:azure_pickaxe",
        "orvale:glow_steel_pickaxe",
        "orvale:rime_pickaxe",
        "orvale:verdant_pickaxe",
    ];
    for i in 0..profile.inventory.slots().len() {
        profile.inventory.set_slot(i, None);
    }
    if preset == "hud_icons_ore" {
        for key in ORE {
            if data::material(key).is_some() {
                let _ = profile.inventory.add_material(key, 1);
            } else {
                let _ = profile.inventory.add_gear(Gear::new(key));
            }
        }
    } else if preset == "hud_icons_books" {
        for gear in book_demo_set() {
            let _ = profile.inventory.add_gear(gear);
        }
    } else if preset == "hud_icons_drops" {
        for key in [
            "orvale:rotting_flesh",
            "orvale:tattered_cloth",
            "orvale:bone",
            "orvale:arrow",
            "orvale:ember",
            "orvale:hide",
            "orvale:antler",
            "orvale:raw_venison",
            "orvale:raw_rabbit",
            "orvale:raw_chicken",
            "orvale:raw_pork",
            "orvale:raw_mutton",
            "orvale:egg",
            "orvale:wheat",
            "orvale:wheat_seeds",
            "orvale:barley",
            "orvale:barley_seeds",
            "orvale:rice",
            "orvale:rice_seeds",
            "orvale:corn",
            "orvale:corn_seeds",
            "orvale:onion",
            "orvale:onion_seeds",
            "orvale:carrot",
            "orvale:potato",
            "orvale:golden_carrot",
            "orvale:baked_potato",
            "orvale:carrot_cake_slice",
            "orvale:cherry_pie_slice",
            "orvale:wheat_pretzel",
            "orvale:honey_biscuit",
            "orvale:wheat_flour",
            "orvale:barley_flour",
            "orvale:wheat_bread",
            "orvale:barley_bread",
        ] {
            if data::material(key).is_some() {
                let _ = profile.inventory.add_material(key, 3);
            } else {
                let _ = profile.inventory.add_gear(Gear::new(key));
            }
        }
    } else if preset == "hud_icons_foods" {
        // The foods of 17 Dec 2026, both sweets as the blocks you put down and as the slices you eat.
        for key in [
            "orvale:golden_carrot",
            "orvale:baked_potato",
            "carrot_cake",
            "orvale:carrot_cake_slice",
            "cherry_pie",
            "orvale:cherry_pie_slice",
            "orvale:wheat_pretzel",
            "orvale:honey_biscuit",
        ] {
            let _ = profile.inventory.add_material(key, 3);
        }
    } else if preset == "hud_icons_hoe" {
        for item in data::ITEMS
            .iter()
            .filter(|i| matches!(i.layer, Layer::Break(Tool::Hoe)))
        {
            let _ = profile.inventory.add_gear(Gear::new(item.key));
        }
    } else {
        for item in data::ITEMS
            .iter()
            .filter(|i| matches!(i.layer, Layer::Armour(_)))
        {
            let _ = profile.inventory.add_gear(Gear::new(item.key));
        }
    }
}

/// The treatment a `hud_rarity_<surface>_<look>` capture forces (`hud_rarity_pack_glow` shows Glow in the Pack).
/// None for any other name, so a plain `hud_rarity_pack` draws the game's own look.
pub fn rarity_capture_look(name: &str) -> Option<RarityLook> {
    let (_, look) = name.strip_prefix("hud_rarity_")?.split_once('_')?;
    RARITY_LOOKS
        .iter()
        .copied()
        .find(|l| l.capture_name() == look)
}

/// The `hud_iconfx_<surface>_t<ms>` captures: the bag and hotbar hold one item of each rarity plus two enchanted
/// pieces, and the effects' clock is held `ms` milliseconds in, so a filmstrip of presets shows the animation.
/// Surfaces: `hotbar`, `pack`, and `burst` (the hotbar with a pickup burst `ms` milliseconds old on every key).
/// Called every frame; any other preset just frees the clock.
pub fn iconfx_capture(hud: &mut Hud, profile: &mut Profile, name: &str) {
    icon_fx::set_clock(None);
    let Some(rest) = name.strip_prefix("hud_iconfx_") else {
        return;
    };
    let Some((kind, ms)) = rest.split_once("_t") else {
        return;
    };
    let t = ms.parse::<f32>().unwrap_or(0.0) / 1000.0;
    {
        enchant_demo(profile);
        let enchanted: Vec<Stack> = profile
            .inventory
            .slots()
            .iter()
            .flatten()
            .filter(|s| matches!(s, Stack::Gear(g) if !g.enchants.is_empty()))
            .cloned()
            .collect();
        rarity_demo(profile);
        // The crafting cells would hand their stacks back to the first free bag slots, so they are emptied.
        hud.grid.iter_mut().for_each(|c| *c = None);
        for (n, s) in enchanted.into_iter().enumerate() {
            profile.inventory.set_slot(7 + n, Some(s.clone()));
            profile.inventory.set_slot(HOTBAR_SIZE + n, Some(s));
        }
        profile.hotbar.select(8);
    }
    icon_fx::set_clock(Some(t));
    if kind == "burst" {
        hud.bursts = (0..HOTBAR_SIZE)
            .filter_map(|k| {
                let stack = profile.inventory.get(k)?;
                Some((Slot::Hotbar(k), t, model::colour(stack)))
            })
            .collect();
    }
}

/// The `hud_pickup_t<ms>` captures: 30 wheat and 9 oak logs picked up over a second and a half, seen `ms` milliseconds after
/// the last one, so a filmstrip shows the count, the wind-up, the burst and the flight. Two thirds of the wheat went to
/// key 3 and the rest to a sack; the logs went to the bag. Replayed from the start each frame, so a shot is exact.
pub fn pickup_capture(hud: &mut Hud, name: &str) {
    hud.streak_clock = None;
    let Some(ms) = name.strip_prefix("hud_pickup_t") else {
        return;
    };
    const LAST: f32 = 1.5;
    let now = LAST + ms.parse::<f32>().unwrap_or(0.0) / 1000.0;
    hud.streaks = streak::Streaks::default();
    hud.pickup_icons = streak::MAX_ICONS;
    let mut landed = Vec::new();
    let steps = (now * 60.0).ceil() as u32;
    for f in 0..steps {
        let t = f as f32 / 60.0;
        if f % 3 == 0 && f / 3 < 30 {
            let n = f / 3;
            let dest = if n % 3 < 2 {
                streak::Dest::Slot(2)
            } else {
                streak::Dest::Sack
            };
            let mut add = |key, dest| {
                let one = Stack::Material { key, count: 1 };
                let rgb = orvale_core::gameplay::rarity::of(&one).colour();
                hud.streaks.add(&one, rgb, dest, 1, t);
            };
            add("orvale:wheat", dest);
            if n % 3 == 0 && n < 27 {
                add("orvale:oak_log", streak::Dest::Bag);
            }
        }
        hud.streaks
            .update(t, usize::from(streak::MAX_ICONS), &mut landed);
    }
    hud.streak_clock = Some(now);
}

/// Clears the bag and fills bag slots 0 to 6 with one item of each rarity, Common to Divine. Hotbar keys 1 to 7 are
/// those slots (the hotbar is the bag's first nine slots). Divine and Mythic come from armour tiers 7 and 6 (gear climbs one rarity a tier).
pub fn rarity_demo(profile: &mut Profile) {
    use orvale_core::gameplay::data;
    const RARE_ITEMS: [&str; 7] = [
        "orvale:oak_log",           // Common
        "oak_sapling",              // Uncommon
        "orvale:pearl",             // Rare
        "orvale:diamond",           // Epic
        "orvale:verdant_ingot",     // Legendary
        "orvale:glow_steel_helmet", // Mythic
        "orvale:rime_helmet",       // Divine
    ];
    for i in 0..profile.inventory.slots().len() {
        profile.inventory.set_slot(i, None);
    }
    for (i, &key) in RARE_ITEMS.iter().enumerate() {
        let stack = if data::material(key).is_some() {
            Stack::Material { key, count: 1 }
        } else {
            Stack::Gear(Gear::new(key))
        };
        profile.inventory.set_slot(i, Some(stack));
    }
    profile.hotbar.select(0);
}

pub fn arm_demo(hud: &mut Hud, profile: &Profile, screen: Rect) {
    match hud.demo {
        // The carried stack persists in `hud.drag`, so the demo starts it once.
        Some(Demo::Carry) if hud.drag.is_none() => {
            let from = Slot::Bag(4);
            let Some(stack) = slots::source_stack(&hud.grid, profile, from) else {
                return;
            };
            let pos = pack::bag_centre(screen, 13) + vec2(-6.0, -30.0);
            hud.drag = Some(Drag {
                from,
                stack,
                origin: pack::bag_centre(screen, 4).to_vec2(),
                pos: pos.to_vec2(),
                vel: Vec2::ZERO,
                tilt: 0.2,
                tilt_vel: 0.0,
                lift: 1.0,
                goal: pos.to_vec2(),
                phase: Phase::Carry,
                t: 1.0,
                held: true,
            });
        }
        // The tooltip is cleared every frame, so the demo sets it again every frame.
        Some(Demo::Tip) => show_demo_tip(hud, profile, screen, 3),
        Some(Demo::TipGear) => show_demo_tip(hud, profile, screen, 4),
        Some(Demo::TipTool) => show_demo_tip(hud, profile, screen, 6),
        Some(Demo::TipPrefix) => show_demo_tip(hud, profile, screen, 4),
        Some(Demo::TipPrefixHelmet) => show_demo_tip(hud, profile, screen, 5),
        Some(Demo::TipPrefixTool) => show_demo_tip(hud, profile, screen, 6),
        Some(Demo::TipPrefixCloak) => show_demo_tip(hud, profile, screen, 7),
        Some(Demo::TipArmour) => show_demo_tip(hud, profile, screen, 6),
        Some(Demo::TipSword) => show_demo_tip(hud, profile, screen, 4),
        Some(Demo::TipStats) => {
            hud.tip_sample = true;
            show_demo_tip(hud, profile, screen, 4);
        }
        Some(Demo::TipChest) => show_demo_tip(hud, profile, screen, 4),
        Some(Demo::TipVerdant) => show_demo_tip(hud, profile, screen, 6),
        Some(Demo::TipColourful) => show_demo_tip(hud, profile, screen, 8),
        Some(Demo::TipColourfulCarpet) => show_demo_tip(hud, profile, screen, 9),
        Some(Demo::TipMaterial) => show_demo_tip(hud, profile, screen, 6),
        Some(Demo::TipMaterialDust) => show_demo_tip(hud, profile, screen, 7),
        Some(Demo::TipNature) => show_demo_tip(hud, profile, screen, 10),
        Some(Demo::TipKnife) => show_demo_tip(hud, profile, screen, 12),
        _ => {}
    }
}

/// Advances the drag one frame: the spring, the phases, and the drop. Draws the ghost, and takes the drop when
/// the pointer is released. Called after the Pack and the hotbar are drawn, so `hud.slots` holds this frame's slots.
pub fn update(ctx: &Context, hud: &mut Hud, profile: &mut Profile) {
    // The creative window closed with a stack from its grid in hand: it goes back into the bag, or stays held when
    // the bag has no room.
    if !hud.creative_open {
        if let Some(stack) = hud.creative_hand.take() {
            hud.creative_hand = slots::stow(profile, stack).err();
        }
    }
    hud.pouch_seen = hud.pouch_now.take();
    let dt = ctx.input(|i| i.stable_dt).min(1.0 / 30.0);
    hud.pops.retain_mut(|(_, age)| {
        *age += dt;
        *age < POP_TIME
    });
    hud.bursts.retain_mut(|(_, age, _)| {
        *age += dt;
        *age < icon_fx::BURST_TIME
    });
    if !hud.bursts.is_empty() {
        ctx.request_repaint();
    }
    let (pointer, released) = ctx.input(|i| (i.pointer.latest_pos(), i.pointer.primary_released()));
    if !hud.creative_open {
        hud.creative_trash = None;
    }
    if !hud.pack_open {
        // Closing the Pack hands the crafting cells back to the bag (what does not fit stays in its cell).
        slots::return_grid(&mut hud.grid, profile);
    }
    if hud.grid.iter().all(Option::is_none) {
        hud.grid_prefer = None;
    }
    // Getting a material unlocks the recipes that use it. Creative has them all.
    hud.unlock_in -= dt;
    if hud.unlock_in <= 0.0 {
        hud.unlock_in = 0.4;
        let held: Vec<&str> = hud.grid.iter().flatten().map(|&(k, _)| k).collect();
        if hud.creative_mode {
            for r in orvale_core::gameplay::recipe::all() {
                profile.collections.unlock_recipe(r.key);
            }
        } else {
            orvale_core::gameplay::recipe::sync_unlocks(profile, &held);
        }
    }
    let Some(mut d) = hud.drag.take() else {
        return;
    };
    // The Pack closed. A stack held by click goes back into the bag, or stays held when the bag has no room.
    if !hud.pack_open {
        if d.held {
            if let Err(stack) = slots::stow(profile, d.stack.clone()) {
                d.stack = stack;
                hud.drag = Some(d);
            }
        }
        return;
    }
    let p = pointer.map_or(d.goal, |q| q.to_vec2());
    // A carried stack clicked (or a dragged one released) on blank space outside the Pack is thrown whole.
    let blank = pointer.is_some_and(|q| {
        !ctx.is_pointer_over_egui()
            && !pack::panel_rect(ctx.content_rect()).contains(q)
            && !hud.slots.iter().any(|(_, r)| r.contains(q))
            && !hud.creative_trash.is_some_and(|r| r.contains(q))
    });
    let clicked = ctx.input(|i| i.pointer.primary_pressed());
    if matches!(d.phase, Phase::Lift | Phase::Carry)
        && blank
        && ((d.held && clicked) || (!d.held && released))
    {
        // A dragged stack still sits in its slot; a click-held one already left it.
        if !d.held {
            slots::discard(profile, d.from);
        }
        hud.throw_out.push(d.stack);
        return;
    }

    match d.phase {
        Phase::Lift | Phase::Carry => {
            // A held stack is put down by a click after the one that picked it up; a dragged one, by the release.
            if takes_release(&d, released) {
                // Released over the creative grid: a bag or hotbar stack is thrown away. Gear stays where it was.
                let over_trash = hud.creative_open
                    && hud.creative_trash.is_some_and(|r| r.contains(p.to_pos2()));
                if over_trash && matches!(d.from, Slot::Bag(_) | Slot::Hotbar(_)) {
                    slots::discard(profile, d.from);
                    hud.drag = None;
                    return;
                }
                let target = hud
                    .slots
                    .iter()
                    .find(|(_, r)| r.contains(p.to_pos2()))
                    .copied();
                let from = d.from;
                release(&mut d, target, |from, to| {
                    slots::apply(&mut hud.grid, profile, from, to)
                });
                if d.phase == Phase::Return
                    && target.is_some_and(|(t, _)| matches!(t, Slot::Pouch | Slot::PouchItem(_)))
                {
                    hud.pouch_refused = Some(ctx.input(|i| i.time));
                }
                pouch_landed(&mut d, profile);
                // A piece that landed in a gear slot sounds as put on; one that came out of one, as taken off.
                if let Phase::Land(to) = d.phase {
                    match (from, to) {
                        (Slot::Gear(_), Slot::Bag(_) | Slot::Hotbar(_)) => {
                            hud.cues.push(orvale_core::sound::Event::Unequip);
                        }
                        (_, Slot::Gear(_)) => hud.cues.push(orvale_core::sound::Event::Equip),
                        _ => {}
                    }
                }
            } else {
                d.goal = p;
                if d.phase == Phase::Lift {
                    d.t += dt;
                    d.lift = motion::out_cubic((d.t / LIFT_TIME).min(1.0));
                    if d.t >= LIFT_TIME {
                        d.phase = Phase::Carry;
                        d.t = 0.0;
                    }
                } else {
                    d.lift = 1.0;
                }
            }
        }
        Phase::Land(_) | Phase::Return => {
            d.t += dt;
            d.lift = (d.lift - dt / SETTLE_TIME).max(0.0);
        }
    }

    // The spring. Carry is soft so the ghost lags; the landing and the return are stiffer and overshoot a little.
    let (k, zeta) = match d.phase {
        Phase::Lift | Phase::Carry => (CARRY_K, CARRY_ZETA),
        Phase::Land(_) => (LAND_K, LAND_ZETA),
        Phase::Return => (RETURN_K, RETURN_ZETA),
    };
    let (mut pos, mut vel) = (d.pos, d.vel);
    spring(&mut pos, &mut vel, d.goal, k, zeta, dt);
    d.pos = pos;
    d.vel = vel;
    let lean_goal = match d.phase {
        Phase::Lift | Phase::Carry => (-d.vel.x * TILT_PER_SPEED).clamp(-TILT_MAX, TILT_MAX),
        _ => 0.0,
    };
    let (mut lean, mut lean_vel) = (vec2(d.tilt, 0.0), vec2(d.tilt_vel, 0.0));
    spring(
        &mut lean,
        &mut lean_vel,
        vec2(lean_goal, 0.0),
        TILT_K,
        TILT_ZETA,
        dt,
    );
    d.tilt = lean.x;
    d.tilt_vel = lean_vel.x;

    // A landing or return ends once the ghost is at rest on its slot. The slots pop in as it goes.
    let arrived = matches!(d.phase, Phase::Land(_) | Phase::Return)
        && d.t > 0.12
        && (d.goal - d.pos).length() < ARRIVE_DIST
        && d.vel.length() < ARRIVE_SPEED;
    let timed_out = matches!(d.phase, Phase::Land(_) | Phase::Return) && d.t > 1.0;
    if arrived || timed_out {
        hud.pops.push((d.from, 0.0));
        if let Phase::Land(to) = d.phase {
            hud.pops.push((to, 0.0));
        }
        return;
    }

    paint_ghost(ctx, &d);
    hud.drag = Some(d);
}

/// After a drop that the pouch took or gave: a talisman dropped in lands on its sorted place (`PouchItem` of where it
/// went, found by the dragged copy), and one dragged out comes from the pouch as a whole, since the index it left now
/// holds the next talisman, which must not be hidden while the ghost flies.
fn pouch_landed(d: &mut Drag, profile: &Profile) {
    let Phase::Land(to) = d.phase else { return };
    if matches!(to, Slot::Pouch | Slot::PouchItem(_)) {
        if let Stack::Gear(g) = &d.stack {
            if let Some(i) = profile.pouch_items().iter().position(|t| t == g) {
                d.phase = Phase::Land(Slot::PouchItem(i));
            }
        }
    }
    if matches!(d.from, Slot::PouchItem(_)) {
        d.from = Slot::Pouch;
    }
}

/// Moves `pos` towards `goal` on a damped spring, in small steps so a long frame stays stable.
fn spring(pos: &mut Vec2, vel: &mut Vec2, goal: Vec2, k: f32, zeta: f32, dt: f32) {
    let (mut x, mut vx) = (pos.x, vel.x);
    let (mut y, mut vy) = (pos.y, vel.y);
    spring::step(&mut x, &mut vx, goal.x, k, zeta, dt);
    spring::step(&mut y, &mut vy, goal.y, k, zeta, dt);
    *pos = vec2(x, y);
    *vel = vec2(vx, vy);
}

/// Draws the ghost: the slot's own bevelled plate and gold outline, lifted off the Pack with a slab edge and a hard
/// shadow, the icon on it turned slightly by the lean. It sits above the Pack and its tooltip.
fn paint_ghost(ctx: &Context, d: &Drag) {
    let p = ctx.layer_painter(LayerId::new(Order::Tooltip, Id::unique("hud_drag")));
    // A stack held by click is drawn bare, with no plate, so the slot under the pointer still shows its own count.
    if d.held {
        paint_held_stack(&p, d.pos.to_pos2(), &d.stack);
        return;
    }
    let scale = 1.0 + 0.1 * d.lift;
    let side = 50.0 * scale;
    let lifted = d.pos.to_pos2() - vec2(0.0, 5.0 * d.lift);
    let r = Rect::from_center_size(lifted, vec2(side, side));
    let look = hotbar_look();
    hotbar::paint_held(
        &p,
        r,
        d.lift,
        d.tilt,
        rarity_edge(&d.stack),
        &look,
        |p, r, _| {
            let icon = 16.0 * scale;
            model::paint_icon_turned(
                p,
                r.center() - vec2(0.0, 1.0),
                icon + 2.0 * scale,
                d.tilt,
                &d.stack,
            );
            if let Stack::Material { count, .. } = d.stack {
                if count > 1 {
                    p.text(
                        r.right_bottom() + vec2(-4.0, -2.0),
                        Align2::RIGHT_BOTTOM,
                        count.to_string(),
                        body(14.0),
                        colour(theme::CREAM),
                    );
                }
            }
        },
    );
}

/// The width of a header label: its text at the label size, the padding, and room for a sparkle each side if starred.

/// The game's side of the item tooltips. The engine HUD asks it to draw the tip for a stack in the hotbar, or the
/// name of an empty gear slot. The game registers its source once, at start (`set_tip_source`).
pub trait TipSource: Sync {
    fn item(&self, ctx: &Context, stack: &Stack, pointer: Pos2, profile: Option<&Profile>);
    /// The tip drawn from the game's sample content, for a capture that wants one shown in the HUD.
    fn sample(&self, ctx: &Context, stack: &Stack, pointer: Pos2, profile: Option<&Profile>);
    fn empty(&self, ctx: &Context, name: &str, pointer: Pos2);
}

static TIP_SOURCE: std::sync::OnceLock<&'static dyn TipSource> = std::sync::OnceLock::new();

/// A small label tooltip for a UI control (a tab, a face button, a header button): a title in its own colour, a key
/// hint, and a few lines of text. Lines may carry the game's colour tags (`&e`, `&7`, `&l`, ...). `accent` colours the
/// plate's edge and the rule under the title. It is drawn by the game's `LabelTips` source, at the pointer, so every
/// label tip reads like the item tooltips (Nate, 10 Dec).
pub struct LabelTip<'a> {
    pub title: &'a str,
    pub title_rgb: [u8; 3],
    pub key: Option<&'a str>,
    pub lines: &'a [&'a str],
    pub accent: [u8; 3],
    /// An optional progress bar under the lines (a collection's milestone, a skill's level).
    pub bar: Option<TipBar<'a>>,
}

/// A tooltip progress bar's data: `have` of `need` in the colour `rgb`, under an optional label such as
/// "MILESTONE 1". Drawn by the game's `tip_progress`; any tooltip can carry one.
pub struct TipBar<'a> {
    pub label: Option<&'a str>,
    pub have: u64,
    pub need: u64,
    pub rgb: [u8; 3],
    /// Adds a `Progress: 52%` line above the bar.
    pub percent: bool,
    /// A yellow line under a second divider, such as `Click to view!` (the Collections menu only).
    pub footer: Option<&'a str>,
    /// A second bar in the same divider, with padding between: label, amount held, amount for the end.
    pub second: Option<(&'a str, u64, u64)>,
    /// The second bar's colour, when it differs from the first's (None keeps `rgb`).
    pub second_rgb: Option<[u8; 3]>,
    /// A title in the top divider (`[ Progress ]`) in place of its diamond.
    pub heading: Option<&'a str>,
}

/// The game's painter for label tooltips; registered once at start (`set_label_tips`).
pub trait LabelTips: Sync {
    fn label(&self, ctx: &Context, tip: &LabelTip, pointer: Pos2);
}

static LABEL_TIPS: std::sync::OnceLock<&'static dyn LabelTips> = std::sync::OnceLock::new();

/// Registers the game's label tooltips. Later calls do nothing.
pub fn set_label_tips(source: &'static dyn LabelTips) {
    let _ = LABEL_TIPS.set(source);
}

/// Draws a label tooltip at the pointer through the game's source; with no source registered nothing is drawn.
pub fn show_label_tip(ctx: &Context, tip: &LabelTip, pointer: Pos2) {
    if let Some(source) = LABEL_TIPS.get() {
        source.label(ctx, tip, pointer);
    }
}

/// Registers the game's item tooltips. Later calls do nothing: the first source stays.
pub fn set_tip_source(source: &'static dyn TipSource) {
    let _ = TIP_SOURCE.set(source);
}

/// Draws the empty gear slot's tooltip through the game's source, if one is registered.
pub fn show_empty_tip(ctx: &Context, name: &str, pointer: Pos2) {
    if let Some(source) = TIP_SOURCE.get() {
        source.empty(ctx, name, pointer);
    }
}

/// Draws the sample tooltip for `stack` through the game's source, if one is registered.
pub fn show_sample_tip(ctx: &Context, stack: &Stack, pointer: Pos2, profile: Option<&Profile>) {
    if let Some(source) = TIP_SOURCE.get() {
        source.sample(ctx, stack, pointer, profile);
    }
}

/// Draws the tooltip for `stack` through the game's source, if one is registered.
pub fn show_tip(ctx: &Context, stack: &Stack, pointer: Pos2, profile: Option<&Profile>) {
    if let Some(source) = TIP_SOURCE.get() {
        source.item(ctx, stack, pointer, profile);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use orvale_core::gameplay::item::Gear;

    fn bag_with_axe() -> (Hud, Profile) {
        let hud = Hud::default();
        let mut profile = fresh_profile();
        for i in 0..8 {
            profile.inventory.set_slot(i, None);
        }
        profile.inventory.set_slot(0, Some(oak_log(5)));
        (hud, profile)
    }

    fn rect() -> Rect {
        Rect::from_min_size(pos2(100.0, 100.0), vec2(50.0, 50.0))
    }

    #[test]
    fn a_shift_click_into_the_pouch_flies_from_the_packs_cell_not_the_hud_hotbar() {
        let ctx = Context::default();
        let (mut hud, mut profile) = bag_with_axe();
        profile
            .inventory
            .set_slot(0, Some(Stack::Gear(Gear::new("orvale:lucky_die"))));
        let under_glass = Rect::from_min_size(pos2(350.0, 660.0), vec2(40.0, 40.0));
        let pack_cell = Rect::from_min_size(pos2(390.0, 560.0), vec2(50.0, 50.0));
        let pouch = Rect::from_min_size(pos2(386.0, 150.0), vec2(294.0, 160.0));
        // The HUD hotbar is drawn first, then the Pack's own row.
        hud.slots.push((Slot::Hotbar(0), under_glass));
        hud.slots.push((Slot::Hotbar(0), pack_cell));
        hud.pouch_seen = Some(pouch);
        hud.shift_held = true;
        assert!(shift_click(&ctx, &mut hud, &mut profile, Slot::Hotbar(0)));
        assert_eq!(profile.pouch_len(), 1);
        let d = hud.drag.as_ref().expect("a flight");
        assert_eq!(d.origin, pack_cell.center().to_vec2());
        assert_eq!(d.phase, Phase::Land(Slot::PouchItem(0)));
    }

    #[test]
    fn shift_click_at_the_enchanting_table_picks_bag_gear_and_never_wears_it() {
        let ctx = Context::default();
        let (mut hud, mut profile) = bag_with_axe();
        profile
            .inventory
            .set_slot(2, Some(Stack::Gear(Gear::new("orvale:lucky_die"))));
        hud.pack_open = true;
        hud.face = Face::Station;
        hud.station_shown = true;
        hud.station = Some(orvale_core::gameplay::station::Station::EnchantingTable);
        hud.shift_held = true;
        let before = profile.inventory.get(2).cloned();
        assert!(shift_click(&ctx, &mut hud, &mut profile, Slot::Bag(2)));
        assert_eq!(profile.inventory.get(2).cloned(), before);
        assert_eq!(hud.station_slot, Some(2));
        // Again deselects, still in the bag.
        assert!(shift_click(&ctx, &mut hud, &mut profile, Slot::Bag(2)));
        assert_eq!(hud.station_slot, None);
        assert_eq!(profile.inventory.get(2).cloned(), before);
    }

    #[test]
    fn a_click_picks_the_whole_stack_up_and_the_next_click_puts_it_down() {
        let ctx = Context::default();
        let (mut hud, mut profile) = bag_with_axe();
        // Empty hand, empty slot: nothing to grab, the caller keeps its own click.
        assert!(!hand_click(
            &ctx,
            &mut hud,
            &mut profile,
            Slot::Bag(3),
            rect(),
            false
        ));
        assert!(hud.drag.is_none());
        // Empty hand, full slot: the whole stack leaves the bag and is held by a click.
        assert!(hand_click(
            &ctx,
            &mut hud,
            &mut profile,
            Slot::Bag(0),
            rect(),
            false
        ));
        let d = hud.drag.as_ref().unwrap();
        assert!(d.held);
        assert_eq!(d.from, Slot::Bag(0));
        assert_eq!(d.stack, oak_log(5));
        assert_eq!(profile.inventory.get(0), None);
        // The release of a click-held stack does not put it down.
        assert!(!takes_release(hud.drag.as_ref().unwrap(), true));
        // A click on an empty slot puts the whole stack down there.
        assert!(hand_click(
            &ctx,
            &mut hud,
            &mut profile,
            Slot::Bag(5),
            rect(),
            false
        ));
        assert!(hud.drag.is_none());
        assert_eq!(profile.inventory.get(5), Some(&oak_log(5)));
    }

    #[test]
    fn a_right_click_picks_one_and_places_one() {
        let ctx = Context::default();
        let (mut hud, mut profile) = bag_with_axe();
        // Empty hand: a right click takes one of the five logs.
        assert!(hand_click(
            &ctx,
            &mut hud,
            &mut profile,
            Slot::Bag(0),
            rect(),
            true
        ));
        assert_eq!(hud.drag.as_ref().unwrap().stack, oak_log(1));
        assert_eq!(profile.inventory.get(0), Some(&oak_log(4)));
        // A right click on an empty slot places that one, and the hand empties.
        assert!(hand_click(
            &ctx,
            &mut hud,
            &mut profile,
            Slot::Bag(5),
            rect(),
            true
        ));
        assert!(hud.drag.is_none());
        assert_eq!(profile.inventory.get(5), Some(&oak_log(1)));
        // A left click takes the four left in slot 0 as a whole stack.
        assert!(hand_click(
            &ctx,
            &mut hud,
            &mut profile,
            Slot::Bag(0),
            rect(),
            false
        ));
        assert_eq!(hud.drag.as_ref().unwrap().stack, oak_log(4));
        // A right click places one on the log stack in slot 5: it grows to two, three stay held.
        assert!(hand_click(
            &ctx,
            &mut hud,
            &mut profile,
            Slot::Bag(5),
            rect(),
            true
        ));
        assert_eq!(profile.inventory.get(5), Some(&oak_log(2)));
        assert_eq!(hud.drag.as_ref().unwrap().stack, oak_log(3));
        // A left click places the three: the stack is five again, and the hand is empty.
        assert!(hand_click(
            &ctx,
            &mut hud,
            &mut profile,
            Slot::Bag(5),
            rect(),
            false
        ));
        assert!(hud.drag.is_none());
        assert_eq!(profile.inventory.get(5), Some(&oak_log(5)));
    }

    #[test]
    fn a_stack_taken_from_the_creative_grid_is_placed_whole_or_one_at_a_time() {
        let ctx = Context::default();
        let (mut hud, mut profile) = bag_with_axe();
        // Left click on the creative grid takes a full stack into the hand; a hotbar cell takes all of it.
        hud.creative_hand = Some(oak_log(99));
        assert!(creative_click(
            &ctx,
            &mut hud,
            &mut profile,
            Slot::Hotbar(3),
            rect(),
            false
        ));
        assert_eq!(profile.inventory.get(3), Some(&oak_log(99)));
        assert!(hud.creative_hand.is_none());
        // Right click takes one: one goes into an empty cell and the rest stay in the hand.
        hud.creative_hand = Some(oak_log(99));
        assert!(creative_click(
            &ctx,
            &mut hud,
            &mut profile,
            Slot::Hotbar(4),
            rect(),
            true
        ));
        assert_eq!(profile.inventory.get(4), Some(&oak_log(1)));
        assert_eq!(hud.creative_hand, Some(oak_log(98)));
    }

    #[test]
    fn a_right_click_pickup_leaves_the_rest_of_the_stack_showing_in_its_slot() {
        let ctx = Context::default();
        let (mut hud, mut profile) = bag_with_axe();
        profile.inventory.set_slot(0, Some(oak_log(97)));
        assert!(hand_click(
            &ctx,
            &mut hud,
            &mut profile,
            Slot::Bag(0),
            rect(),
            true
        ));
        assert_eq!(hud.drag.as_ref().unwrap().stack, oak_log(1));
        // The source slot keeps its 96 and is not hidden, unlike a dragged stack.
        assert_eq!(profile.inventory.get(0), Some(&oak_log(96)));
        assert!(!hides(&hud, &profile, Slot::Bag(0)));
        // A dragged stack still hides its source.
        hud.drag = None;
        start(&ctx, &mut hud, &profile, Slot::Bag(0), rect());
        assert!(hides(&hud, &profile, Slot::Bag(0)));
    }

    #[test]
    fn a_dragged_stack_takes_no_click_and_is_put_down_by_the_release() {
        let ctx = Context::default();
        let (mut hud, mut profile) = bag_with_axe();
        start(&ctx, &mut hud, &profile, Slot::Bag(0), rect());
        assert!(hand_click(
            &ctx,
            &mut hud,
            &mut profile,
            Slot::Bag(5),
            rect(),
            false
        ));
        assert!(!hud.drag.as_ref().unwrap().held);
        assert_eq!(profile.inventory.get(5), None);
        assert!(takes_release(hud.drag.as_ref().unwrap(), true));
    }

    #[test]
    fn a_dragged_stack_is_put_down_by_the_release_alone() {
        let ctx = Context::default();
        let (mut hud, profile) = bag_with_axe();
        start(&ctx, &mut hud, &profile, Slot::Bag(0), rect());
        let d = hud.drag.as_ref().unwrap();
        assert!(!d.held);
        assert!(takes_release(d, true));
    }

    #[test]
    fn putting_down_flies_into_a_slot_that_takes_it_and_back_otherwise() {
        let ctx = Context::default();
        let (mut hud, profile) = bag_with_axe();
        start(&ctx, &mut hud, &profile, Slot::Bag(0), rect());
        let mut d = hud.drag.take().unwrap();
        let there = Rect::from_min_size(pos2(300.0, 100.0), vec2(50.0, 50.0));
        // Taken: lands in the slot, goal at its centre.
        release(&mut d, Some((Slot::Bag(4), there)), |from, to| {
            assert_eq!((from, to), (Slot::Bag(0), Slot::Bag(4)));
            true
        });
        assert_eq!(d.phase, Phase::Land(Slot::Bag(4)));
        assert_eq!(d.goal, there.center().to_vec2());
        // Refused: back to where it came from.
        release(&mut d, Some((Slot::Bag(4), there)), |_, _| false);
        assert_eq!(d.phase, Phase::Return);
        assert_eq!(d.goal, d.origin);
        // Not over any slot: also back, and the move is never asked for.
        release(&mut d, None, |_, _| panic!("no slot, no move"));
        assert_eq!(d.phase, Phase::Return);
    }

    #[test]
    fn tap_then_tap_moves_the_stack_between_slots() {
        let ctx = Context::default();
        let (mut hud, mut profile) = bag_with_axe();
        assert!(hand_click(
            &ctx,
            &mut hud,
            &mut profile,
            Slot::Bag(0),
            rect(),
            false
        ));
        assert!(hand_click(
            &ctx,
            &mut hud,
            &mut profile,
            Slot::Bag(4),
            rect(),
            false
        ));
        assert!(profile.inventory.get(0).is_none());
        assert_eq!(profile.inventory.get(4), Some(&oak_log(5)));
    }

    /// One Pack frame's motion, as `show` steps it.
    fn frame(hud: &mut Hud, dt: f32) {
        hud.step_pack_motion(dt);
    }

    /// Opening the creative window on its first tab must turn the grid in. Before the fix the turn never started, so
    /// the All tab drew at opacity 0 until a tab was clicked.
    #[test]
    fn opening_the_creative_window_turns_its_grid_in() {
        let mut hud = Hud::default();
        hud.open_creative();
        let curve = terrane_ui::motion::out_cubic;
        assert!(
            hud.creative_turn.moving(),
            "the grid's turn must start on open"
        );
        hud.creative_turn.step(1.0);
        assert!(
            hud.creative_turn.eased(curve) > 0.99,
            "the grid must end fully shown"
        );
        // Pressing E again while it is open must not restart the turn and blank the grid.
        hud.open_creative();
        assert!(!hud.creative_turn.moving());
        assert!(hud.creative_turn.eased(curve) > 0.99);
    }

    /// Presses of M and E at 60 fps (1/60 s), each followed by three frames: each press restarts the swap from
    /// wherever it is. After a second of rest with no presses, the Pack must sit shown on its face, not part-way.
    #[test]
    fn a_book_swap_restarted_every_few_frames_still_lands_at_60_fps() {
        let mut hud = Hud::default();
        let dt = 1.0 / 60.0;
        for i in 0..240 {
            if i % 2 == 0 {
                hud.press_book();
            } else {
                hud.press_pack();
            }
            for _ in 0..3 {
                frame(&mut hud, dt);
            }
        }
        for _ in 0..60 {
            frame(&mut hud, dt);
        }
        assert!(
            hud.book_t.shown() || hud.book_t.hidden(),
            "book swap stuck part-way"
        );
        assert!(
            hud.pack_motion.shown() || hud.pack_motion.hidden(),
            "Pack stuck part-way"
        );
        if hud.pack_open {
            assert_eq!(
                hud.book_open,
                hud.book_t.shown(),
                "the swap must end on the face that is open"
            );
        }
    }

    /// After any run of E, M and switch-chip presses at any pace, the Pack settles: open and fully shown with its face
    /// at rest and live, or shut and hidden. (A Pack stuck part-way showed greyed out and took no clicks.)
    #[test]
    fn the_pack_always_settles_whatever_the_key_presses() {
        let mut seed = 0x2545_F491_u32;
        let mut next = move || {
            seed ^= seed << 13;
            seed ^= seed >> 17;
            seed ^= seed << 5;
            seed
        };
        for _ in 0..400 {
            let mut hud = Hud::default();
            for _ in 0..(next() % 14 + 1) {
                match next() % 4 {
                    0 => {
                        hud.press_pack();
                    }
                    1 => {
                        hud.press_book();
                    }
                    2 if hud.pack_open => hud.set_book_open(!hud.book_open),
                    _ => {}
                }
                // Anything from a single frame to a good part of a second between presses.
                for _ in 0..(next() % 40) {
                    frame(&mut hud, 1.0 / 60.0);
                }
            }
            for _ in 0..180 {
                frame(&mut hud, 1.0 / 60.0);
            }
            if hud.pack_open {
                assert!(hud.pack_motion.shown(), "open Pack stuck part-way");
                if hud.book_open {
                    assert!(hud.book_t.shown(), "book face stuck part-way");
                } else {
                    assert!(hud.book_t.hidden(), "gear face stuck part-way");
                }
            } else {
                assert!(hud.pack_motion.hidden(), "shut Pack stuck part-way");
            }
        }
    }

    fn oak_log(count: u32) -> Stack {
        Stack::Material {
            key: "orvale:oak_log",
            count,
        }
    }

    #[test]
    fn a_save_keeps_the_resting_drops_and_not_one_sliding_into_another() {
        let mut hud = Hud::default();
        hud.spawn(oak_log(3), Vec3::new(1.0, 47.0, 2.0), 0.0);
        hud.spawn(oak_log(2), Vec3::new(9.0, 47.0, 2.0), 0.0);
        hud.drops[1].ghost = Some(Ghost {
            to: Vec3::new(1.0, 47.0, 2.0),
            start: 0.0,
        });
        let kept = hud.saved_drops();
        assert_eq!(kept.len(), 1);
        assert_eq!(kept[0].0, oak_log(3));
        assert_eq!(kept[0].1, Vec3::new(1.0, 47.0, 2.0));
    }

    #[test]
    fn the_storage_rows_are_slots_after_the_hotbar() {
        let profile = fresh_profile();
        // The hotbar keys point at the first nine bag slots, and no storage slot is one of them.
        for key in 0..HOTBAR_SIZE {
            assert_eq!(profile.hotbar.binding(key), Some(key));
        }
        assert_eq!(
            profile.inventory.slots().len(),
            orvale_core::gameplay::inventory::DEFAULT_SLOTS
        );
        // The demo's storage stacks sit past the hotbar, so the storage row does not repeat the hotbar row.
        let mut hud = Hud::default();
        let mut profile = fresh_profile();
        demo(&mut hud, &mut profile, Vec3::ZERO, Vec3::Z, false);
        assert!(profile.inventory.get(HOTBAR_SIZE).is_some());
        assert_ne!(profile.inventory.get(HOTBAR_SIZE), profile.inventory.get(0));
    }

    #[test]
    fn breaking_a_trunk_drops_a_log_on_its_cell() {
        let mut hud = Hud::default();
        hud.broke(
            terrane_core::block::Block::Trunk as BlockId,
            [4, 9, -2],
            1.0,
        );
        assert_eq!(hud.drops.len(), 1);
        assert_eq!(hud.drops[0].stack, oak_log(1));
        // It pops out of the cell's centre and comes to rest a little off it, on the same floor.
        assert_eq!(hud.drops[0].from, Vec3::new(4.5, 9.0, -1.5));
        let off = hud.drops[0].ground - Vec3::new(4.5, 9.0, -1.5);
        assert!(
            off.y == 0.0 && off.length() > 0.1 && off.length() < 0.3,
            "{off}"
        );
    }

    /// Every vertex of a ground shadow or pool (marked `actor::SHADOW`) in `frame`.
    fn shadow_verts(frame: &Frame) -> Vec<[f32; 3]> {
        frame
            .world
            .iter()
            .filter(|v| v.pos[3] == crate::actor::SHADOW)
            .map(|v| [v.pos[0], v.pos[1], v.pos[2]])
            .collect()
    }

    #[test]
    fn a_block_broken_in_mid_air_drops_to_the_real_ground_and_its_shadow_stays_there() {
        let mut hud = Hud::default();
        // Ground top at y = 3 (cells below y = 3 are solid); the block was mined at y = 10.
        hud.broke_n(
            terrane_core::block::Block::Stone as BlockId,
            [0, 10, 0],
            1,
            0.0,
            0.0,
            |_, y, _| y < 3,
        );
        let d = &hud.drops[0];
        assert_eq!(d.ground.y, 3.0, "it lands on the ground, not at the cell");
        assert_eq!(d.shadow_y, 3.0);
        assert!(d.fall > 0.5, "it falls for a while: {}", d.fall);
        assert!(d.pickup_at > PICKUP_DELAY + 0.5, "not taken mid-fall");
        // Mid-fall the shadow is on the ground and the item is high above it: no shadow, no pool.
        let (eye, fwd) = (Vec3::new(0.5, 6.0, 4.0), Vec3::NEG_Z);
        let mut frame = Frame::default();
        hud.draw_drops(&mut frame, 0.1, eye, fwd);
        assert!(shadow_verts(&frame).is_empty(), "no shadow while far up");
        // Once landed, the shadow lies at the ground and nowhere else.
        let mut frame = Frame::default();
        hud.draw_drops(&mut frame, 5.0, eye, fwd);
        let verts = shadow_verts(&frame);
        assert!(!verts.is_empty());
        assert!(verts.iter().all(|v| (v[1] - 3.0).abs() < 0.05), "{verts:?}");
    }

    #[test]
    fn a_thrown_item_high_in_the_air_has_no_shadow_or_pool_and_a_landed_one_has_both_on_the_ground()
    {
        let mut hud = Hud::default();
        let mut profile = fresh_profile();
        profile.inventory.add_material("orvale:oak_log", 5).unwrap();
        hud.throw_slot(
            &mut profile,
            0,
            Vec3::new(0.0, 12.0, 0.0),
            Vec3::Z,
            0.0,
            |_, _, _| false,
            |spot| spot,
        );
        let (eye, fwd) = (Vec3::new(0.0, 12.0, -3.0), Vec3::Z);
        hud.step_tosses(0.1, |_, y, _| y <= 0);
        let mut frame = Frame::default();
        hud.draw_drops(&mut frame, 0.1, eye, fwd);
        assert!(shadow_verts(&frame).is_empty(), "no floating shadow");
        hud.step_tosses(8.0, |_, y, _| y <= 0);
        let mut frame = Frame::default();
        hud.draw_drops(&mut frame, 8.0, Vec3::new(0.0, 3.0, -2.0), fwd);
        let verts = shadow_verts(&frame);
        assert!(!verts.is_empty());
        assert!(verts.iter().all(|v| (v[1] - 1.0).abs() < 0.05), "{verts:?}");
    }

    #[test]
    fn drops_of_one_item_a_block_and_a_half_apart_pull_into_one_stack() {
        let mut hud = Hud::default();
        hud.spawn(oak_log(3), Vec3::new(0.0, 4.0, 0.0), 0.0);
        hud.spawn(oak_log(2), Vec3::new(1.4, 4.4, 0.4), 0.0);
        hud.merge_drops(2.0);
        assert_eq!(hud.drops[0].stack, oak_log(5));
    }

    #[test]
    fn nearby_drops_of_one_item_merge_and_the_joiner_slides_in() {
        let mut hud = Hud::default();
        hud.spawn(oak_log(3), Vec3::new(0.0, 4.0, 0.0), 0.0);
        hud.spawn(oak_log(2), Vec3::new(0.6, 4.0, 0.0), 0.0);
        // Too far to merge, and a different item close by.
        hud.spawn(oak_log(1), Vec3::new(5.0, 4.0, 0.0), 0.0);
        hud.spawn(
            Stack::Material {
                key: "orvale:sap",
                count: 1,
            },
            Vec3::new(0.3, 4.0, 0.3),
            0.0,
        );
        hud.merge_drops(1.0);
        assert_eq!(hud.drops[0].stack, oak_log(5));
        assert!(hud.drops[1].ghost.is_some(), "the joiner slides in");
        assert!(hud.drops[2].ghost.is_none() && hud.drops[3].ghost.is_none());
        // Once its slide is over, the joiner is gone and the count stays on the first.
        hud.merge_drops(1.0 + MERGE_TIME + 0.3);
        assert_eq!(hud.drops.len(), 3);
        assert_eq!(hud.drops[0].stack, oak_log(5));
    }

    #[test]
    fn drops_do_not_merge_past_the_stack_limit_or_as_gear() {
        let mut hud = Hud::default();
        hud.spawn(oak_log(60), Vec3::ZERO, 0.0);
        hud.spawn(oak_log(60), Vec3::new(0.2, 0.0, 0.0), 0.0);
        hud.spawn(
            Stack::Gear(Gear::new("orvale:oak_axe")),
            Vec3::new(3.0, 0.0, 0.0),
            0.0,
        );
        hud.spawn(
            Stack::Gear(Gear::new("orvale:oak_axe")),
            Vec3::new(3.2, 0.0, 0.0),
            0.0,
        );
        hud.merge_drops(2.0);
        assert!(hud.drops.iter().all(|d| d.ghost.is_none()));
    }

    #[test]
    fn culling_skips_far_and_behind_and_caps_the_count() {
        let mut hud = Hud::default();
        let eye = Vec3::ZERO;
        let fwd = Vec3::NEG_Z;
        // 200 drops ahead in a line, one far away, one behind.
        for i in 0..200 {
            hud.spawn(
                oak_log(1),
                Vec3::new(0.0, -1.0, -3.0 - i as f32 * 0.15),
                0.0,
            );
        }
        hud.spawn(oak_log(1), Vec3::new(0.0, -1.0, -(DRAW_RANGE + 5.0)), 0.0);
        hud.spawn(oak_log(1), Vec3::new(0.0, -1.0, 8.0), 0.0);
        let mut frame = Frame::default();
        hud.draw_drops(&mut frame, 5.0, eye, fwd);
        let mesh = model::drop_mesh(&oak_log(1));
        let per = mesh.triangles() * 3;
        // At most DRAW_CAP drops' worth of model triangles (plus pools and shadows).
        assert!(
            frame.world.len() <= DRAW_CAP * (per + 12),
            "{} verts",
            frame.world.len()
        );
        assert!(!frame.world.is_empty());
    }

    /// Times the drop draw for 256 drops of mixed items, all in view. `cargo test --release -p terrane_app --lib
    /// drop_draw_bench -- --ignored --nocapture`.
    #[test]
    #[ignore]
    fn drop_draw_bench() {
        let keys = [
            "grass_tuft",
            "cobble",
            "orvale:oak_log",
            "orvale:sap",
            "grass",
            "poppy",
            "orvale:gem_dust",
            "oak_sapling",
        ];
        let mut hud = Hud::default();
        for i in 0..DROP_CAP {
            let a = i as f32 * 0.37;
            let r = 2.0 + (i % 40) as f32 * 0.9;
            let stack = Stack::Material {
                key: keys[i % keys.len()],
                count: 1 + (i % 20) as u32,
            };
            hud.spawn(stack, Vec3::new(a.sin() * r * 0.5, -1.0, -r), 0.0);
        }
        let mut frame = Frame::default();
        hud.draw_drops(&mut frame, 5.0, Vec3::ZERO, Vec3::NEG_Z);
        let runs = 200;
        let start = std::time::Instant::now();
        for i in 0..runs {
            frame.clear();
            hud.draw_drops(&mut frame, 5.0 + i as f32 * 0.016, Vec3::ZERO, Vec3::NEG_Z);
        }
        let per = start.elapsed().as_secs_f64() * 1000.0 / runs as f64;
        // Digest of the last frame's vertices: a perf-only change must leave it as it is.
        let mut h: u64 = 1469598103934665603;
        for b in bytemuck::cast_slice::<_, u8>(&frame.world) {
            h = (h ^ *b as u64).wrapping_mul(1099511628211);
        }
        println!(
            "256 drops: {per:.3} ms a frame on the CPU, {} vertices ({} triangles), digest {h:x}",
            frame.world.len(),
            frame.world.len() / 3
        );
    }

    #[test]
    fn breaking_stone_drops_stone() {
        let mut hud = Hud::default();
        hud.broke(terrane_core::block::Block::Stone as BlockId, [0, 5, 0], 1.0);
        assert_eq!(hud.drops.len(), 1);
        assert_eq!(
            hud.drops[0].stack,
            Stack::Material {
                key: "stone",
                count: 1
            }
        );
    }

    /// A material no sack takes, so a pickup test reaches the Pack.
    fn dust(count: u32) -> Stack {
        Stack::Material {
            key: "orvale:stick",
            count,
        }
    }

    #[test]
    fn a_sack_material_is_picked_up_into_its_sack_before_the_pack() {
        let mut hud = Hud::default();
        let mut profile = fresh_profile();
        hud.spawn(oak_log(3), Vec3::new(10.0, 4.0, 10.0), 0.0);
        hud.pick_up(&mut profile, Vec3::new(10.5, 4.0, 10.0), 1.0);
        hud.pick_up(
            &mut profile,
            Vec3::new(10.5, 4.0, 10.0),
            1.0 + FLY_TIME + 0.01,
        );
        assert!(hud.drops.is_empty());
        assert_eq!(profile.inventory.count("orvale:oak_log"), 0);
        assert_eq!(profile.sacks.count("orvale:oak_log"), 3);
    }

    #[test]
    fn a_drop_is_picked_up_in_range_after_the_delay() {
        let mut hud = Hud::default();
        let mut profile = fresh_profile();
        hud.spawn(dust(1), Vec3::new(10.0, 4.0, 10.0), 0.0);
        // Too soon after landing: left on the ground, not flying.
        hud.pick_up(&mut profile, Vec3::new(10.0, 4.0, 10.0), 0.1);
        assert_eq!(hud.drops.len(), 1);
        assert!(hud.drops[0].flight.is_none());
        // Out of range: left.
        hud.pick_up(&mut profile, Vec3::new(20.0, 4.0, 10.0), 1.0);
        assert!(hud.drops[0].flight.is_none());
        // Near, after the delay: it starts to fly, and is taken on arrival.
        hud.pick_up(&mut profile, Vec3::new(10.5, 4.0, 10.0), 1.0);
        assert!(hud.drops[0].flight.is_some());
        assert_eq!(profile.inventory.count("orvale:stick"), 0, "not taken yet");
        hud.pick_up(
            &mut profile,
            Vec3::new(10.5, 4.0, 10.0),
            1.0 + FLY_TIME + 0.01,
        );
        assert!(hud.drops.is_empty());
        assert_eq!(profile.inventory.count("orvale:stick"), 1);
    }

    #[test]
    fn a_drop_near_the_player_flies_to_them_on_an_arc() {
        let mut hud = Hud::default();
        let mut profile = fresh_profile();
        hud.spawn(dust(1), Vec3::new(10.0, 4.0, 10.0), 0.0);
        // 1.8 blocks off: inside the attraction range, so it flies.
        let feet = Vec3::new(11.8, 4.0, 10.0);
        hud.pick_up(&mut profile, feet, 1.0);
        let flight = hud.drops[0].flight.expect("it flies");
        // Halfway, it is above the straight line from where it lay to the player's centre.
        let mid = flight.position(1.0 + FLY_TIME * 0.5);
        let straight = flight.from.lerp(flight.to, 0.25);
        assert!(mid.y > straight.y + 0.1, "the flight arcs");
        // At arrival it is at the player's centre.
        let end = flight.position(1.0 + FLY_TIME);
        assert!((end - (feet + Vec3::Y * 0.9)).length() < 1e-4);
    }

    #[test]
    fn a_drop_outside_the_attraction_range_is_left_alone() {
        let mut hud = Hud::default();
        let mut profile = fresh_profile();
        hud.spawn(dust(1), Vec3::new(10.0, 4.0, 10.0), 0.0);
        // 2.5 blocks off: beyond ATTRACT_RANGE, so it does not fly.
        hud.pick_up(&mut profile, Vec3::new(12.5, 4.0, 10.0), 1.0);
        assert!(hud.drops[0].flight.is_none());
    }

    #[test]
    fn a_new_drop_falls_onto_its_hover_and_bounces_then_rests() {
        // It starts `DROP_FALL` above the hover, touches the ground at each bounce, and is at rest well before
        // the pickup delay ends (so a drop is never taken mid-bounce).
        assert!((landing_height(0.0) - DROP_FALL).abs() < 1e-6);
        let mut last = landing_height(0.0);
        let mut touches = 0;
        let mut airborne = true;
        let mut t = 0.0;
        while t < PICKUP_DELAY {
            let h = landing_height(t);
            assert!(h >= -1e-4, "never below the hover: {h}");
            // A touch is each time the drop comes back down to the hover from the air.
            let on_hover = h <= 1e-3;
            if on_hover && airborne {
                touches += 1;
            }
            airborne = !on_hover;
            // Heights only fall or rise along one arc; the drop is continuous, so steps are small.
            assert!((h - last).abs() < 0.05, "a jump of {} at {t}", h - last);
            last = h;
            t += 1.0 / 600.0;
        }
        assert!(
            touches >= DROP_BOUNCES,
            "lands and bounces: {touches} touches"
        );
        assert!(
            landing_height(PICKUP_DELAY) == 0.0,
            "at rest by the pickup delay"
        );
    }

    #[test]
    fn a_full_bag_turns_a_flying_drop_away_and_it_waits_to_retry() {
        let mut hud = Hud::default();
        let mut profile = fresh_profile();
        for slot in 0..orvale_core::gameplay::inventory::DEFAULT_SLOTS {
            profile
                .inventory
                .set_slot(slot, Some(Stack::Gear(Gear::new("orvale:oak_axe"))));
        }
        hud.spawn(dust(1), Vec3::new(0.0, 0.0, 0.0), 0.0);
        hud.pick_up(&mut profile, Vec3::ZERO, 5.0);
        // Arrival: the bag is full, so the drop stays and goes back to the ground.
        hud.pick_up(&mut profile, Vec3::ZERO, 5.0 + FLY_TIME + 0.01);
        assert_eq!(hud.drops.len(), 1, "a full bag must keep the drop");
        assert!(hud.drops[0].flight.is_none());
        assert!(hud.drops[0].retry_at > 5.0 + FLY_TIME);
    }

    #[test]
    fn the_shadow_fades_out_as_the_item_rises() {
        assert_eq!(shadow_fade(0.0), 1.0);
        assert_eq!(shadow_fade(3.0), 0.0);
        assert!(shadow_fade(0.9) > 0.0 && shadow_fade(0.9) < 1.0);
    }

    #[test]
    fn the_shadow_of_a_thrown_item_is_on_the_ground_below_it() {
        // A floor whose top is y = 5 under a column at x 0, z 0. An item at y 9.3 above it casts on y = 5.
        let floor = |_: i32, y: i32, _: i32| y <= 4;
        assert_eq!(floor_below([0.5, 9.3, 0.5], &floor), 5.0);
        assert_eq!(floor_below([0.5, 4.2, 0.5], &floor), 5.0);
        // Open air under the whole search: the bottom of the search.
        assert_eq!(
            floor_below([0.5, 9.3, 0.5], &|_, _, _| false),
            (9 - SHADOW_SEARCH) as f32
        );
    }

    #[test]
    fn throwing_a_whole_stack_loses_and_doubles_nothing() {
        let mut hud = Hud::default();
        let mut profile = fresh_profile();
        profile.inventory.add_material("chest", 40).unwrap();
        let mut throw = |hud: &mut Hud, profile: &mut Profile| {
            hud.throw_slot_all(
                profile,
                0,
                Vec3::new(0.0, 2.0, 0.0),
                Vec3::new(0.0, -1.0, 0.1),
                3.0,
                |_, y, _| y <= 0,
                |spot| spot,
            );
        };
        throw(&mut hud, &mut profile);
        assert_eq!((profile.inventory.count("chest"), hud.drops.len()), (0, 1));
        assert!(matches!(
            hud.drops[0].stack,
            Stack::Material { count: 40, .. }
        ));
        // The slot is empty now, so another press throws nothing.
        throw(&mut hud, &mut profile);
        assert_eq!(hud.drops.len(), 1);
        for i in 0..60 {
            let now = 6.0 + i as f32 / 20.0;
            hud.step_tosses(now, |_, y, _| y <= 0);
            let feet = hud.drops.first().map_or(Vec3::Y, |d| d.ground);
            hud.pick_up(&mut profile, feet, now);
        }
        assert_eq!((profile.inventory.count("chest"), hud.drops.len()), (40, 0));
    }

    #[test]
    fn throwing_a_slot_takes_one_unit_and_launches_it_along_the_look() {
        let mut hud = Hud::default();
        let mut profile = fresh_profile();
        profile.inventory.add_material("orvale:oak_log", 5).unwrap();
        let eye = Vec3::new(0.0, 2.0, 0.0);
        // Open air: nothing is solid, so the item leaves the hand and flies.
        hud.throw_slot(
            &mut profile,
            0,
            eye,
            Vec3::new(0.0, 0.0, 1.0),
            3.0,
            |_, _, _| false,
            |spot| spot,
        );
        assert_eq!(profile.inventory.count("orvale:oak_log"), 4);
        assert_eq!(hud.drops.len(), 1);
        let d = &hud.drops[0];
        assert!(d.toss.is_some(), "it is in the air");
        assert_eq!(
            d.pickup_at,
            3.0 + TOSS_PICKUP_DELAY,
            "a thrown item waits 2 s"
        );
        assert!(d.toss.unwrap().vel[2] > 4.0, "it moves along the look");
        // A floor whose top is y = 1: the item flies, lands and comes to rest on it, ahead of the hand.
        hud.step_tosses(6.0, |_, y, _| y <= 0);
        let d = &hud.drops[0];
        assert!(d.toss.is_none(), "it has come to rest");
        assert!(
            (d.ground.y - 1.0).abs() < 1e-3,
            "on the floor: {}",
            d.ground.y
        );
        assert!(d.ground.z > 1.0, "it went forward: {}", d.ground.z);
    }

    #[test]
    fn a_throw_from_inside_a_block_is_set_down_a_step_ahead() {
        let mut hud = Hud::default();
        let mut profile = fresh_profile();
        profile.inventory.add_material("orvale:oak_log", 2).unwrap();
        // Every cell is solid: the hand is inside a block, so no flight starts and the item lies on the floor.
        hud.throw_slot(
            &mut profile,
            0,
            Vec3::new(0.0, 2.0, 0.0),
            Vec3::new(0.0, 0.0, 1.0),
            3.0,
            |_, _, _| true,
            |spot| spot,
        );
        assert_eq!(profile.inventory.count("orvale:oak_log"), 1);
        assert!(hud.drops[0].toss.is_none());
        assert!(hud.drops[0].ground.z > 0.0);
    }

    #[test]
    fn the_preview_eases_toward_the_pointer_without_snapping() {
        let mut p = preview::Preview::default();
        let aim = preview::Aim {
            body: 0.0,
            twist: 0.9,
            nod: 0.0,
        };
        let first = p.step(aim, 0.0, 0.0);
        let later = p.step(aim, 0.0, 0.05);
        let head = |pose: &terrane_core::anim::Pose| pose.joints[terrane_core::anim::HEAD].twist;
        assert!(
            head(&first).abs() < 0.9,
            "the head must not snap in one frame"
        );
        assert!(
            head(&later).abs() > head(&first).abs(),
            "the head keeps turning"
        );
    }

    #[test]
    fn a_dragged_ghost_is_not_counted_twice_but_a_held_stack_is() {
        let ctx = Context::default();
        let (mut hud, profile) = bag_with_axe();
        let log = "orvale:oak_log";
        assert_eq!(hud.owned(&profile, log), 5);
        // A drop has landed in cell 3 (the bag slot is empty and the cell holds 5), the ghost is still flying.
        let mut profile = profile;
        profile.inventory.set_slot(0, None);
        hud.grid[3] = Some((log, 5));
        let mut ghost = new_drag(&ctx, Slot::Bag(0), oak_log(5), rect(), false);
        ghost.phase = Phase::Land(Slot::Craft(3));
        hud.drag = Some(ghost);
        assert_eq!(hud.owned(&profile, log), 5, "the ghost must not add 5 more");
        // A stack held by click is out of the bag, so it counts.
        hud.grid[3] = None;
        hud.drag = Some(new_drag(&ctx, Slot::Bag(0), oak_log(5), rect(), true));
        assert_eq!(hud.owned(&profile, log), 5);
    }

    #[test]
    fn a_click_during_a_landing_drag_is_not_swallowed() {
        let ctx = Context::default();
        let (mut hud, mut profile) = bag_with_axe();
        // The drop has landed in cell 0; the ghost is still flying.
        profile.inventory.set_slot(0, None);
        hud.grid[0] = Some(("orvale:oak_log", 10));
        let mut ghost = new_drag(&ctx, Slot::Bag(0), oak_log(10), rect(), false);
        ghost.phase = Phase::Land(Slot::Craft(0));
        hud.drag = Some(ghost);
        // A right click on the cell takes one log at once.
        assert!(hand_click(
            &ctx,
            &mut hud,
            &mut profile,
            Slot::Craft(0),
            rect(),
            true
        ));
        assert_eq!(hud.grid[0], Some(("orvale:oak_log", 9)));
        let d = hud.drag.as_ref().expect("one log is in the hand");
        assert!(d.held);
        assert_eq!(d.stack, oak_log(1));
        // A drag still being carried keeps swallowing clicks.
        hud.drag = Some(new_drag(&ctx, Slot::Bag(1), oak_log(2), rect(), false));
        assert!(hand_click(
            &ctx,
            &mut hud,
            &mut profile,
            Slot::Craft(0),
            rect(),
            true
        ));
        assert_eq!(hud.grid[0], Some(("orvale:oak_log", 9)));
    }
}

#[cfg(test)]
mod hotbar_bench {
    use super::*;
    use egui::{pos2, vec2, Context, RawInput, Rect};

    /// Times the hotbar's egui pass: the shapes, then tessellation, with the selection moving every 30 frames so the
    /// slide and lift run. Ignored by default. Run with `cargo test --release -p terrane_app -- --ignored hotbar_draw_bench --nocapture`.
    #[test]
    #[ignore]
    fn hotbar_draw_bench() {
        let ctx = Context::default();
        let mut hud = Hud::default();
        let mut profile = fresh_profile();
        let frames = 600;
        let mut run_ms = 0.0_f64;
        let mut tess_ms = 0.0_f64;
        let mut meshes = 0;
        for i in 0..frames {
            if i % 30 == 0 {
                profile.hotbar.select((i / 30) % HOTBAR_SIZE);
            }
            let input = RawInput {
                screen_rect: Some(Rect::from_min_size(pos2(0.0, 0.0), vec2(1280.0, 720.0))),
                ..Default::default()
            };
            let t0 = std::time::Instant::now();
            let out = ctx.run_ui(input, |ui| show_hotbar(ui.ctx(), &mut hud, &profile));
            let t1 = std::time::Instant::now();
            let prims = ctx.tessellate(out.shapes, out.pixels_per_point);
            let t2 = std::time::Instant::now();
            meshes = prims.len();
            run_ms += (t1 - t0).as_secs_f64() * 1000.0;
            tess_ms += (t2 - t1).as_secs_f64() * 1000.0;
        }
        println!(
            "hotbar: {:.3} ms a frame in egui, {:.3} ms tessellating, {} clipped meshes (over {frames} frames)",
            run_ms / frames as f64,
            tess_ms / frames as f64,
            meshes
        );
    }
}

#[cfg(test)]
mod pickup_range_tests {
    use super::*;

    #[test]
    fn each_pickup_range_point_is_one_block() {
        assert_eq!(attract_range(0.0), 2.0);
        assert_eq!(attract_range(1.0), 3.0);
        assert_eq!(attract_range(10.0), 12.0);
        assert_eq!(attract_range(-9.0), 0.0);
    }
}

#[cfg(test)]
mod drop_stress {
    use super::*;

    /// A flat field: the ground is the block row under y = 64.
    fn field(_: i32, y: i32, _: i32) -> bool {
        y < 64
    }

    /// Everything a stress run measured.
    struct Run {
        spawned: u64,
        taken: u64,
        left_on_ground: u64,
        peak_drops: usize,
        worst_ms: [f64; 3],
    }

    /// One player standing in a field at the origin: `breaks_per_s` crops broken a second, each giving `n` of the main
    /// drop plus a seed drop and a bonus drop, over `secs` seconds at 60 frames a second. Items are counted by `count`.
    fn farm(breaks_per_s: f32, n: u32, secs: f32, wide: bool, bag_free: bool) -> Run {
        let mut hud = Hud::default();
        let mut profile = fresh_profile();
        if !bag_free {
            for i in 0..profile.inventory.slots().len() {
                profile.inventory.set_slot(
                    i,
                    Some(Stack::Material {
                        key: "stone",
                        count: 99,
                    }),
                );
            }
        }
        let mut frame = crate::actor::Frame::default();
        let (mut spawned, mut peak) = (0u64, 0usize);
        let mut worst = [0.0f64; 3];
        let (mut fx_peak, mut vert_peak) = (0usize, 0usize);
        let dt = 1.0 / 60.0;
        let mut owed = 0.0f32;
        let mut k = 0i32;
        let mut now = 0.0f32;
        let frames = (secs * 60.0) as usize;
        let feet = Vec3::new(0.5, 64.0, 0.5);
        for _ in 0..frames {
            now += dt;
            owed += breaks_per_s * dt;
            while owed >= 1.0 {
                owed -= 1.0;
                k += 1;
                // Crops over a 21 x 21 patch (or a long row when not `wide`), so drops lie in many spots.
                let (x, z) = if wide {
                    (k % 21 - 10, (k / 21) % 21 - 10)
                } else {
                    (k % 40 - 20, 0)
                };
                let ground = Vec3::new(x as f32 + 0.5, 64.0, z as f32 + 0.5);
                for (key, c) in [("wheat", n), ("wheat_seeds", 3), ("hay", 1)] {
                    hud.spawn_from(
                        Stack::Material { key, count: c },
                        ground + Vec3::Y * 0.5,
                        ground,
                        now,
                    );
                    spawned += u64::from(c);
                }
            }
            let t = std::time::Instant::now();
            hud.step_tosses(now, field);
            let t1 = std::time::Instant::now();
            hud.pick_up(&mut profile, feet, now);
            let t2 = std::time::Instant::now();
            frame.clear();
            hud.draw_drops(&mut frame, now, feet + Vec3::Y * 1.6, Vec3::X);
            let t3 = std::time::Instant::now();
            fx_peak = fx_peak.max(hud.cues.len() + hud.pickup_bursts.len());
            vert_peak = vert_peak.max(frame.world.len() + frame.boxes.len());
            hud.cues.clear();
            hud.pickup_bursts.clear();
            peak = peak.max(hud.drops.len());
            for (i, a) in [(t, t1), (t1, t2), (t2, t3)].iter().enumerate() {
                worst[i] = worst[i].max((a.1 - a.0).as_secs_f64() * 1000.0);
            }
        }
        // Let everything still flying land.
        for _ in 0..600 {
            now += dt;
            hud.pick_up(&mut profile, feet, now);
        }
        let inv: u64 = ["wheat", "wheat_seeds", "hay"]
            .iter()
            .map(|k| u64::from(profile.inventory.count(k)))
            .sum();
        let ground: u64 = hud.overflow_count()
            + hud
                .drops
                .iter()
                .map(|d| match d.stack {
                    Stack::Material { key, count } if key != "stone" => u64::from(count),
                    _ => 0,
                })
                .sum::<u64>();
        println!("  peak fx entries in a frame {fx_peak}, peak world verts+boxes {vert_peak}");
        Run {
            spawned,
            taken: inv,
            left_on_ground: ground,
            peak_drops: peak,
            worst_ms: worst,
        }
    }

    /// Hundreds of Farming Fortune: every break gives tens of items. No item may vanish.
    #[test]
    fn a_fortune_farm_loses_no_items() {
        for (rate, n, wide) in [(20.0, 40, true), (30.0, 120, false), (60.0, 30, true)] {
            let r = farm(rate, n, 20.0, wide, true);
            println!(
                "rate {rate}/s n {n}: spawned {} bag {} ground {} peak {} worst ms step {:.2} pick {:.2} draw {:.2}",
                r.spawned, r.taken, r.left_on_ground, r.peak_drops, r.worst_ms[0], r.worst_ms[1], r.worst_ms[2]
            );
            assert_eq!(
                r.taken + r.left_on_ground,
                r.spawned,
                "items vanished at rate {rate} n {n}"
            );
        }
    }

    /// A full bag turns every drop away: nothing is lost and the drop list stays bounded.
    #[test]
    fn a_full_bag_keeps_items_on_the_ground_bounded() {
        let r = farm(30.0, 40, 15.0, true, false);
        println!(
            "full bag: spawned {} ground {} peak {}",
            r.spawned, r.left_on_ground, r.peak_drops
        );
        assert!(r.peak_drops <= 1024);
        assert_eq!(
            r.taken + r.left_on_ground,
            r.spawned,
            "items vanished with a full bag"
        );
    }

    /// Hundreds of different items lying about (too far apart to merge): the draw stays bounded and cheap.
    #[test]
    fn hundreds_of_distinct_drops_draw_cheaply() {
        let keys: Vec<&'static str> = orvale_core::gameplay::inventory::giveable()
            .iter()
            .filter(|g| orvale_core::gameplay::data::item(g.key).is_none())
            .map(|g| g.key)
            .take(60)
            .collect();
        assert!(keys.len() >= 20);
        let mut hud = Hud::default();
        for k in 0..900 {
            let (x, z) = ((k % 30) as f32 * 2.0 - 30.0, (k / 30) as f32 * 2.0 - 30.0);
            let key = keys[(k * 7) % keys.len()];
            hud.spawn(
                Stack::Material { key, count: 1 },
                Vec3::new(x, 64.0, z),
                0.0,
            );
        }
        let mut frame = crate::actor::Frame::default();
        let eye = Vec3::new(0.0, 66.0, 0.0);
        for dir in [Vec3::X, Vec3::Z] {
            frame.clear();
            hud.draw_drops(&mut frame, 5.0, eye, dir); // warm the mesh cache
        }
        let t = std::time::Instant::now();
        let n = 50;
        let mut bytes = 0;
        for _ in 0..n {
            frame.clear();
            hud.draw_drops(&mut frame, 5.0, eye, Vec3::X);
            bytes = frame.world.len() * std::mem::size_of::<crate::actor::Vert>()
                + frame.boxes.len() * std::mem::size_of::<crate::gpu_particles::BoxInst>();
        }
        println!(
            "900 distinct drops (lod {}, instanced {}): {:.3} ms a frame, {} verts, {} boxes, {:.1} KB",
            drop_lod(),
            crate::gpu_particles::on(),
            t.elapsed().as_secs_f64() * 1000.0 / n as f64,
            frame.world.len(),
            frame.boxes.len(),
            bytes as f64 / 1024.0
        );
        assert!(bytes < 40 * 1024 * 1024);
    }
}

// A drop storm for GPU and CPU stress runs (`TERRANE_DROP_STORM`). Off unless the variable is set.
///
// `TERRANE_DROP_STORM=<per_s>,<items>,<secs>,<kinds>,<radius>` makes `per_s` breaks a second for `secs` seconds. Each break
// drops `items` of one of `kinds` different materials (chosen round the ring so the drops do not all merge) on the
// ground within `radius` blocks of the player, falling from head height like a broken crop. Example, a farm with
// hundreds of Fortune: `20,40,30,24,6`. A thousand scattered items to walk through: `200,1,5,40,22`.
// It only calls `Hud::spawn_from`, the same path a block break uses, so the pickup, merge, overflow and draw code under
// test is the real one. Every 2 seconds it prints one `drop_storm` line to stderr.
mod storm {
    use super::*;

    /// The parsed variable.
    #[derive(Clone, Copy, Debug, PartialEq)]
    pub struct Storm {
        pub per_s: f32,
        pub items: u32,
        pub secs: f32,
        pub kinds: usize,
        pub radius: f32,
    }

    /// The storm the environment asks for, read once.
    pub fn from_env() -> Option<Storm> {
        static S: std::sync::OnceLock<Option<Storm>> = std::sync::OnceLock::new();
        *S.get_or_init(|| parse(&std::env::var("TERRANE_DROP_STORM").ok()?))
    }

    fn parse(text: &str) -> Option<Storm> {
        let v: Vec<f32> = text
            .split(',')
            .filter_map(|p| p.trim().parse().ok())
            .collect();
        if v.len() < 3 {
            return None;
        }
        Some(Storm {
            per_s: v[0].max(0.0),
            items: (v[1] as u32).max(1),
            secs: v[2].max(0.0),
            kinds: v.get(3).map_or(8, |k| (*k as usize).clamp(1, 200)),
            radius: v.get(4).copied().unwrap_or(4.0).clamp(0.0, 40.0),
        })
    }

    /// State kept between frames.
    #[derive(Default)]
    pub struct StormState {
        start: Option<f32>,
        owed: f32,
        last: f32,
        made: u64,
        next_print: f32,
        keys: Vec<&'static str>,
    }

    impl Hud {
        /// Called once a frame with the player's feet. `solid` is the world's collision.
        pub fn storm_step(&mut self, now: f32, feet: Vec3, solid: impl Fn(i32, i32, i32) -> bool) {
            let Some(s) = from_env() else {
                return;
            };
            let mut st = std::mem::take(&mut self.storm);
            let start = *st.start.get_or_insert(now);
            if st.keys.is_empty() {
                st.keys = orvale_core::gameplay::inventory::giveable()
                    .iter()
                    .filter(|g| orvale_core::gameplay::data::item(g.key).is_none())
                    .map(|g| g.key)
                    .collect();
            }
            let dt = (now - st.last).clamp(0.0, 0.1);
            st.last = now;
            if now - start <= s.secs && !st.keys.is_empty() {
                st.owed += s.per_s * dt;
                while st.owed >= 1.0 {
                    st.owed -= 1.0;
                    st.made += 1;
                    let k = st.made as usize;
                    let key = st.keys[(k * 7) % s.kinds.min(st.keys.len())];
                    let ang = (k as f32) * 2.399_963; // golden angle, so spots never repeat
                    let r = s.radius * ((k % 17) as f32 / 17.0).sqrt();
                    let (x, z) = (feet.x + ang.cos() * r, feet.z + ang.sin() * r);
                    let cell = [
                        x.floor() as i32,
                        feet.y.floor() as i32 + 1,
                        z.floor() as i32,
                    ];
                    let ground = Vec3::new(
                        cell[0] as f32 + 0.5,
                        floor_from(cell[0], cell[1], cell[2], &solid),
                        cell[2] as f32 + 0.5,
                    );
                    let from = ground + Vec3::Y * ((feet.y + 1.5 - ground.y).max(0.0));
                    self.spawn_from(
                        Stack::Material {
                            key,
                            count: s.items,
                        },
                        from,
                        ground,
                        now,
                    );
                }
            }
            if now >= st.next_print {
                st.next_print = now + 2.0;
                eprintln!(
                    "drop_storm t={:.1} breaks={} drops={} overflow={}",
                    now - start,
                    st.made,
                    self.drops.len(),
                    self.overflow_count(),
                );
            }
            self.storm = st;
        }
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn parses_the_variable() {
            let s = parse("20,40,30,24,6").unwrap();
            assert_eq!((s.items, s.kinds), (40, 24));
            assert_eq!(parse("1,2"), None);
            assert_eq!(parse("a,b,c"), None);
        }
    }
}

#[cfg(test)]
mod crowd_merge_tests {
    use super::*;

    /// A swept 20x20 field: each cell leaves `wheat` wheat and `seeds` seeds. Returns (drops, items) after merging.
    fn swept(wheat: u32, seeds: u32) -> (usize, u32) {
        let mut hud = Hud::default();
        for x in 0..20 {
            for z in 0..20 {
                let at = Vec3::new(x as f32 + 0.5, 0.0, z as f32 + 0.5);
                for (key, count) in [("wheat", wheat), ("wheat_seeds", seeds)] {
                    hud.spawn(Stack::Material { key, count }, at, 0.0);
                }
            }
        }
        for k in 0..600 {
            hud.merge_drops(5.0 + k as f32 * MERGE_EVERY);
        }
        let items = hud
            .drops
            .iter()
            .map(|d| match d.stack {
                Stack::Material { count, .. } => count,
                Stack::Gear(_) => 0,
            })
            .sum();
        (hud.drops.len(), items)
    }

    #[test]
    fn a_swept_field_ends_as_few_drops_and_keeps_every_item() {
        for (wheat, seeds) in [(1, 2), (11, 22)] {
            let (drops, items) = swept(wheat, seeds);
            println!("swept field {wheat}+{seeds}: {drops} drops, {items} items");
            assert_eq!(items, 400 * (wheat + seeds), "items lost or made");
            // The fewest drops that can hold them, with room for the last partial heaps.
            let least = (400 * wheat).div_ceil(99) + (400 * seeds).div_ceil(99);
            assert!(drops <= least as usize + CROWD_DROPS, "{drops} drops");
        }
    }
}
