//! The game's HUD: the hotbar, the Pack (E), dropped items and pickup.
//!
//! Game code, so it lives in the app and not in the engine. It reads `orvale_core::gameplay` for the bag, the hotbar
//! and rarity, draws the hotbar and the Pack with egui (`show`), and draws drops and the player preview as
//! figures and cubes (`draw_drops`, `draw_preview`). Nothing here touches the world directly: a block that
//! breaks reaches it through `Msg::Broke`, and a drop leaves the world through pickup.

mod craft;
pub mod fps;
pub mod health;
pub mod hotbar;
pub mod icons;
pub mod item_title;
pub mod model;
pub mod pack;
pub(crate) mod preview;
pub mod readout;

use crate::actor::Frame;
use crate::menu::look;
use crate::menu::tooltip::{follow_pos, sparkle, stat_row};
use egui::{
    pos2, vec2, Align2, Color32, Context, FontFamily, FontId, Id, LayerId, Order, Painter, Pos2,
    Rect, Sense, Stroke, Vec2,
};
use glam::Vec3;
use orvale_core::gameplay::inventory::{Stack, HOTBAR_SIZE};
use orvale_core::gameplay::item::Gear;
use orvale_core::gameplay::loot;
use orvale_core::gameplay::profile::Profile;
use orvale_core::gameplay::rarity::{self, Rarity};
use orvale_core::gameplay::slots::{self, Slot};
use orvale_core::gameplay::tip;
use orvale_core::theme::{self, Rgb};
use terrane_core::noise::smoothstep;
use terrane_core::spring;
use terrane_ui::motion::{self, Tween};

/// A dropped item cannot be picked up for this long after it lands, so a drop is not taken straight back.
pub const PICKUP_DELAY: f32 = 0.6;
/// How near (across the ground, in blocks) the player must be for a drop to fly to them. Was 2.5: a drop two and a
/// half blocks off flew across the room. Two blocks is the reach a player walks past without stopping.
pub const ATTRACT_RANGE: f32 = 2.0;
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
/// How high a drop's flight arcs above the straight line, in blocks.
const ARC_HEIGHT: f32 = 0.7;
/// After a full bag turns a flying drop away, it waits this long before it may fly again, in seconds.
const RETRY_DELAY: f32 = 1.0;
/// The height of the item above the ground when it hovers, in blocks (the draw's resting hover).
const HOVER: f32 = 0.55;
/// Most drops kept in the world at once. The oldest go first.
const DROP_CAP: usize = 256;
/// Drops of the same item lying closer than this (across the ground, in blocks) merge into one stack.
pub const MERGE_RANGE: f32 = 1.0;
/// How often resting drops look for a neighbour to merge with, in seconds.
const MERGE_EVERY: f32 = 0.2;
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
}

impl Flight {
    /// Where the item is at `now`: a curve that speeds up into the player and rises a little on the way.
    fn position(&self, now: f32) -> Vec3 {
        let t = ((now - self.start) / FLY_TIME).clamp(0.0, 1.0);
        let pull = t * t;
        let arc = ARC_HEIGHT * (std::f32::consts::PI * t).sin();
        self.from.lerp(self.to, pull) + Vec3::Y * arc
    }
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

/// The HUD's state. The bag, hotbar and equipment are in the `Profile`, which the app owns.
#[derive(Default)]
pub struct Hud {
    /// Sounds the Hud asks for this frame (a pickup, a drop, a Pack or book change). The app drains them each frame and
    /// plays them, so the Hud itself never touches audio.
    pub cues: Vec<orvale_core::sound::Event>,
    /// The Pack is open (E). While it is, the mouse is free and the world does not dig.
    pub pack_open: bool,
    /// The label of the key bound to the Hearthbook and to the Pack, as the player set them in Settings (for example
    /// "M" or "Ctrl + Z"). The app writes these each frame, so a rebind shows at once. Empty until the first frame.
    pub hub_key: String,
    pub pack_key: String,
    /// How far the Pack has opened: a shared `motion::Tween`, 0 shut to 1 open. It plays toward `pack_open`.
    pub pack_motion: Tween,
    /// The Pack shows its book (M) rather than gear and crafting (E). The flag and `book_t` change together.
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
    /// When resting drops next look for a neighbour to merge with (`merge_drops`), on the app clock.
    merge_at: f32,
    /// Sample drops a capture asked for, as (eye, forward), waiting until the terrain under them has arrived.
    pub demo_drops: Option<(Vec3, Vec3)>,
    /// The `hud_drops_plank` capture also drops a plank and a glow stone beside the sample drops (see `spawn_plank_demo`).
    pub demo_plank: bool,
    /// The crafting window is open (from the Pack's crafting button).
    pub craft_open: bool,
    /// How far the crafting window has slid in: a shared `motion::Tween`, 0 just opened to 1 in place.
    pub craft_t: Tween,
    /// What the crafting search bar holds.
    pub craft_search: String,
    /// The creative window is open (E in Creative mode). It is a face of the Pack: `pack_open` is true too.
    pub creative_open: bool,
    /// The creative window's selected tab: 0 is All, then the categories in order.
    pub creative_tab: usize,
    /// The creative window's search text.
    pub creative_search: String,
    /// The first visible row of the creative grid (the target).
    pub creative_scroll: usize,
    /// The grid's scroll as it eases toward `creative_scroll`, in rows.
    pub creative_scroll_pos: f32,
    /// The creative window's visibility: 0 hidden, 1 shown. It fades and rises in and out, as the Pack does.
    pub creative_t: Tween,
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
    /// The creative grid's rectangle while the window is open (set by the game each frame). A bag or hotbar stack
    /// released over it is thrown away.
    pub creative_trash: Option<Rect>,
    /// The last craft failed, so the window says why.
    pub craft_failed: bool,
    /// How far the crafting window's recipe list is scrolled, in points from its top.
    pub craft_scroll: f32,
    /// The 2 by 2 crafting grid: the material kind and count placed in each cell, `None` when empty.
    pub grid: [Option<(&'static str, u32)>; 4],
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
}

/// A fresh profile for a new game: hotbar keys 1 to 9 point at bag slots 1 to 9.
pub fn fresh_profile() -> Profile {
    let mut profile = Profile::new();
    for key in 0..HOTBAR_SIZE {
        profile.hotbar.bind(key, key);
    }
    profile
}

/// Fills the bag for a `hud_*` capture: a few materials, a reforged axe on hotbar key 3, two pieces of armour and
/// the charm, and, when `drops` is set, three drops on the ground ahead of the eye. `floor` gives the ground under a
/// spot, so the drops land on the terrain. Only the capture scripts call this.
pub fn demo(hud: &mut Hud, profile: &mut Profile, eye: Vec3, forward: Vec3, drops: bool) {
    let _ = profile.inventory.add_material("orvale:oak_log", 64);
    let _ = profile.inventory.add_material("orvale:sap", 9);
    let _ = profile.inventory.add_material("orvale:sapling", 4);
    let _ = profile.inventory.add_material("orvale:gem_dust", 2);
    let mut axe = Gear::new("orvale:oak_axe");
    axe.prefix = Some("orvale:swift");
    let _ = profile.inventory.add_gear(axe);
    let _ = profile.inventory.add_gear(Gear::new("orvale:hearth_cloak"));
    let _ = profile
        .inventory
        .add_gear(Gear::new("orvale:seedling_charm"));
    // The axe sits in bag slot 4: hotbar key 3 points there. The cloak and charm are worn.
    // Eight logs and two sap in the 2 by 2 grid, the axe's real counts, so the output shows the axe the bag can make.
    hud.grid = [
        Some(("orvale:oak_log", 8)),
        Some(("orvale:sap", 2)),
        None,
        None,
    ];
    profile.hotbar.bind(2, 4);
    profile.hotbar.select(2);
    hud.selected = 4;

    let _ = profile.equip(5);
    let _ = profile.equip(6);
    // Blocks and a plant, so the hotbar and the Pack show block and plant icons beside the gear.
    let _ = profile.inventory.add_material("grass_tuft", 12);
    let _ = profile.inventory.add_material("cobble", 32);
    let _ = profile.inventory.add_material("grass", 16);
    // The storage rows start after the hotbar's slots, so they hold their own stacks, not the hotbar's.
    for (k, (key, count)) in [
        ("orvale:oak_log", 40),
        ("orvale:gem_dust", 12),
        ("orvale:sapling", 20),
    ]
    .into_iter()
    .enumerate()
    {
        let slot = HOTBAR_SIZE + k * 3;
        profile
            .inventory
            .set_slot(slot, Some(Stack::Material { key, count }));
    }
    hud.demo_drops = drops.then_some((eye, forward));
}

/// Puts one item on hotbar key 1 and selects it, for the `hand_hold_*` captures: `grass` a grass tuft, `block` a
/// cobble block, `axe` the oak axe.
pub fn demo_hold(profile: &mut Profile, what: &str) {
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

impl Hud {
    /// Advance the Pack's open motion and the book swap by `dt`. The swap must not outlive its own time on the wall
    /// clock: the step moves a little per frame, so at a low frame rate a swap could run for seconds and keep the
    /// book's clicks off. Past its longest span it lands, at any frame rate.
    pub fn step_pack_motion(&mut self, dt: f32) {
        self.pack_motion.step(dt);
        self.book_t.step(dt);
        if self.book_t.moving()
            && self
                .book_since
                .is_some_and(|t| t.elapsed().as_secs_f32() > pack::BOOK_SWAP_MAX_SECS)
        {
            self.book_t.pose(if self.book_open { 1.0 } else { 0.0 });
        }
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

    /// Show the book (`true`) or gear and crafting (`false`) in the Pack. The swap plays from where it is, so a quick
    /// second press turns it round without a jump. The crafting window closes: it belongs to the gear face.
    pub fn set_book_open(&mut self, open: bool) {
        if open != self.book_open {
            self.cues.push(orvale_core::sound::Event::PageTurn);
        }
        if !self.book_t.moving() {
            // At rest the tween takes the book's own timings (longer than a menu's, it is a bigger move).
            let at = self.book_t.linear();
            self.book_t = Tween::new(pack::BOOK_OPEN_SECS, pack::BOOK_CLOSE_SECS);
            self.book_t.pose(at);
        }
        self.book_since = Some(std::time::Instant::now());
        self.book_open = open;
        self.book_t.go(open);
        if open {
            self.craft_open = false;
        }
    }

    /// E: opens the Pack on gear and crafting; with the book showing it swaps back to gear; with gear showing it
    /// closes the Pack. Returns what the app must do besides: `Some(true)` to take the mouse (Pack opened), `Some(false)`
    /// to give it back (Pack closed), `None` for neither.
    /// E in Creative mode: opens the creative window, or closes whatever face of the Pack is open.
    pub fn press_creative(&mut self) -> Option<bool> {
        if self.pack_open {
            self.shut_pack();
            Some(false)
        } else {
            self.open_creative();
            Some(true)
        }
    }

    /// Opens the creative window on its current tab. It rises and fades in, as the Pack does.
    pub fn open_creative(&mut self) {
        if !self.creative_open {
            // The grid's turn tween starts at 0 (hidden). Nothing else starts it on open, so without this the grid stays
            // invisible until a tab is clicked. Start the turn here, as a tab click does.
            self.creative_turn.pose(0.0);
            self.creative_turn.go(true);
        }
        self.creative_open = true;
        self.creative_t.go(true);
        self.set_pack_open(true);
        self.set_book_open(false);
        self.book_t.pose(0.0);
    }

    pub fn press_pack(&mut self) -> Option<bool> {
        if self.pack_open {
            if self.book_open {
                self.set_book_open(false);
                None
            } else {
                self.shut_pack();
                Some(false)
            }
        } else {
            self.show_pack(false);
            Some(true)
        }
    }

    /// M: opens the Pack on the book, swaps to the book from gear, or closes the Pack when the book is showing. The
    /// second value is true when the book must start from its first page.
    pub fn press_book(&mut self) -> (Option<bool>, bool) {
        if self.creative_open {
            self.show_pack(true);
            return (None, true);
        }
        if self.pack_open {
            if self.book_open {
                self.shut_pack();
                (Some(false), false)
            } else {
                self.set_book_open(true);
                (None, true)
            }
        } else {
            self.show_pack(true);
            (Some(true), true)
        }
    }

    /// Opens the Pack already on its book (`book`) or on gear and crafting.
    pub fn show_pack(&mut self, book: bool) {
        // Leaving the creative window fades it out; the Pack takes over once that has finished.
        self.creative_open = false;
        self.creative_t.go(false);
        self.set_pack_open(true);
        self.set_book_open(book);
        self.book_t.pose(if book { 1.0 } else { 0.0 });
    }

    /// Closes the Pack and the crafting window.
    pub fn shut_pack(&mut self) {
        self.creative_open = false;
        self.creative_t.go(false);
        self.set_pack_open(false);
        // The book is a face of the Pack. Closing the Pack closes it too, or the flag stays set and the next M
        // reopens the Pack already showing the book (Escape hid both, so the book flag was the only stale state).
        self.set_book_open(false);
        self.craft_open = false;
        self.craft_t.pose(0.0);
    }

    /// A block was broken at `cell`. The material it gives (if any) lands where it was, with any bonus beside it.
    pub fn broke(&mut self, block: u8, cell: [i32; 3], now: f32) {
        self.broke_n(block, cell, 1, 0.0, now);
    }

    /// `broke`, with `count` of the main drop (Mining Fortune can make it more than 1) and `ore_luck`,
    /// the Ore Luck fraction that raises the rare bonus rolls (see `loot::bonus_drop`).
    pub fn broke_n(&mut self, block: u8, cell: [i32; 3], count: u32, ore_luck: f32, now: f32) {
        let ground = Vec3::new(cell[0] as f32 + 0.5, cell[1] as f32, cell[2] as f32 + 0.5);
        // Each drop pops out of the block's centre and slides to a spot a little off it, picked from the cell so the
        // same break always scatters the same way. A bonus drop (sap, gem dust) goes the other way.
        let h = (cell[0].wrapping_mul(73_856_093)
            ^ cell[1].wrapping_mul(19_349_663)
            ^ cell[2].wrapping_mul(83_492_791)) as u32;
        let angle = (h % 360) as f32 * std::f32::consts::PI / 180.0;
        let off = Vec3::new(angle.cos(), 0.0, angle.sin()) * 0.22;
        if let Some(key) = loot::material_for_block(block, cell) {
            self.spawn_from(
                Stack::Material {
                    key,
                    count: count.max(1),
                },
                ground,
                ground + off,
                now,
            );
        }
        if let Some(key) = loot::bonus_drop(block, cell, ore_luck) {
            self.spawn_from(
                Stack::Material { key, count: 1 },
                ground,
                ground - off * 1.4,
                now,
            );
        }
    }

    /// Puts an item on the ground at `ground`, sliding out to it from `from` as it lands.
    pub fn spawn_from(&mut self, stack: Stack, from: Vec3, ground: Vec3, now: f32) {
        self.spawn(stack, ground, now);
        if let Some(d) = self.drops.last_mut() {
            d.from = from;
        }
    }

    /// Merges resting drops of the same item that lie within `MERGE_RANGE` of each other into one stack, up to the
    /// stack limit. The one that joins slides into the other (`Ghost`) and the other pulses. Gear never merges (each
    /// piece is its own). Checked every `MERGE_EVERY` seconds, not every frame.
    pub fn merge_drops(&mut self, now: f32) {
        if now < self.merge_at {
            return;
        }
        self.merge_at = now + MERGE_EVERY;
        let resting = |d: &Drop| {
            d.flight.is_none() && d.ghost.is_none() && now - d.born >= SCATTER_TIME + 0.2
        };
        let n = self.drops.len();
        for i in 0..n {
            if !resting(&self.drops[i]) {
                continue;
            }
            let Stack::Material { key, count } = self.drops[i].stack else {
                continue;
            };
            for j in (i + 1)..n {
                if !resting(&self.drops[j]) {
                    continue;
                }
                let Stack::Material { key: k2, count: c2 } = self.drops[j].stack else {
                    continue;
                };
                let (a, b) = (self.drops[i].ground, self.drops[j].ground);
                let flat = Vec3::new(a.x - b.x, 0.0, a.z - b.z).length();
                if k2 != key || flat > MERGE_RANGE || (a.y - b.y).abs() > 0.6 {
                    continue;
                }
                let total = count + c2;
                if total > orvale_core::gameplay::inventory::STACK_LIMIT {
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
        self.drops
            .retain(|d| d.ghost.is_none_or(|g| now - g.start < MERGE_TIME));
    }

    /// The items on the ground that a save keeps, with the ground under each. A drop that is sliding into another
    /// one is left out: the one it joined keeps the count.
    pub fn saved_drops(&self) -> Vec<(Stack, Vec3)> {
        self.drops
            .iter()
            .filter(|d| d.ghost.is_none())
            .map(|d| (d.stack.clone(), d.ground))
            .collect()
    }

    /// Puts an item on the ground at `ground`.
    pub fn spawn(&mut self, stack: Stack, ground: Vec3, now: f32) {
        if self.drops.len() >= DROP_CAP {
            self.drops.remove(0);
        }
        let phase = self.drops.len() as f32 * 1.7 + ground.x * 0.9 + ground.z * 0.6;
        self.drops.push(Drop {
            stack,
            ground,
            born: now,
            phase,
            flight: None,
            retry_at: 0.0,
            from: ground,
            pop: f32::NEG_INFINITY,
            ghost: None,
        });
    }

    /// Drops one unit of bag slot `slot` at `feet`, a step ahead along `forward` (the horizontal part). `floor`
    /// gives the ground under that step, so the drop lands on the terrain.
    pub fn drop_slot(
        &mut self,
        profile: &mut Profile,
        slot: usize,
        feet: Vec3,
        forward: Vec3,
        now: f32,
        floor: impl Fn(Vec3) -> Vec3,
    ) {
        if let Some(stack) = profile.inventory.take_one(slot) {
            self.cues.push(orvale_core::sound::Event::ItemDrop);
            let step = Vec3::new(forward.x, 0.0, forward.z).normalize_or_zero() * 1.1;
            self.spawn(stack, floor(feet + step), now);
        }
    }

    /// Moves the drops near the player into the bag. A drop within `ATTRACT_RANGE` flies to the player's centre
    /// along a curve and is taken when it arrives. A full bag turns it away, and it lands again.
    pub fn pick_up(&mut self, profile: &mut Profile, feet: Vec3, now: f32) {
        let centre = feet + Vec3::Y * (terrane_core::player::HEIGHT * 0.5);
        self.merge_drops(now);
        self.drops.retain_mut(|d| {
            // A merged drop is only an animation now; it goes once it has slid into the drop it joined.
            if let Some(g) = d.ghost {
                return now - g.start < MERGE_TIME;
            }
            if now - d.born < PICKUP_DELAY {
                return true;
            }
            if let Some(flight) = d.flight.as_mut() {
                flight.to = centre;
                if now - flight.start < FLY_TIME {
                    return true;
                }
                if profile.inventory.add_stack(d.stack.clone()).is_ok() {
                    self.cues.push(orvale_core::sound::Event::ItemPickup);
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
            let near = dx * dx + dz * dz <= ATTRACT_RANGE * ATTRACT_RANGE && dy.abs() <= 2.0;
            if near {
                d.flight = Some(Flight {
                    from: d.ground + Vec3::Y * HOVER,
                    to: centre,
                    start: now,
                });
            }
            true
        });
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
        if shown.len() > DRAW_CAP {
            shown.select_nth_unstable_by(DRAW_CAP, |a, b| a.0.total_cmp(&b.0));
            shown.truncate(DRAW_CAP);
        }
        for (dist, i) in shown {
            let d = &self.drops[i];
            let bob = (now * 2.4 + d.phase).sin();
            let hover = HOVER + 0.09 * bob;
            let spin = now * 1.8 + d.phase;
            let age = now - d.born;
            // A new drop falls onto its hover and bounces there (`landing_height`), sliding out from where it came
            // from; a flying drop follows its curve; a merged one slides into the drop it joined, shrinking.
            let slide = smoothstep(0.0, 1.0, age / SCATTER_TIME);
            let rest = d.from.lerp(d.ground, slide);
            let (base, mut scale) = match (d.ghost, d.flight) {
                (Some(g), _) => {
                    let t = smoothstep(0.0, 1.0, (now - g.start) / MERGE_TIME);
                    let p = (d.ground + Vec3::Y * hover).lerp(g.to + Vec3::Y * hover, t);
                    (p, 1.0 - 0.7 * t)
                }
                (None, Some(f)) => (f.position(now), 1.0),
                (None, None) => (rest + Vec3::Y * (hover + landing_height(age)), 1.0),
            };
            // The drop that took in another swells and settles back.
            let p = (now - d.pop) / MERGE_POP_TIME;
            if (0.0..1.0).contains(&p) {
                scale *= 1.0 + 0.28 * (p * std::f32::consts::PI).sin() * (1.0 - p);
            }
            let detail = if dist <= FULL_RANGE {
                model::Detail::Full
            } else if dist <= NEAR_RANGE {
                model::Detail::Near
            } else {
                model::Detail::Far
            };
            if detail != model::Detail::Far {
                frame.blob(rest, 0.22 - 0.03 * (hover - 0.5), 0.4);
            }
            let copies = match d.stack {
                Stack::Material { count, .. } if count >= 16 => 3,
                Stack::Material { count, .. } if count >= 2 => 2,
                _ => 1,
            };
            let mesh = model::drop_mesh(&d.stack);
            model::draw_drop(frame, &mesh, base, spin, scale, copies, eye, rest, detail);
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
    egui::Area::new(Id::new("hud_hotbar"))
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
                    }
                });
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

/// The hotbar drawn under the glass while the Pack is open. It is blurred with the rest of the screen, so it draws the
/// cells only. It takes no drops: the Pack's own hotbar row does.
pub fn hotbar_under(ctx: &Context, profile: &Profile) {
    let look = hotbar_look();
    let selected = profile.hotbar.selected();
    egui::Area::new(Id::new("hud_hotbar"))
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

/// Everything the HUD draws this frame: the hotbar, and the Pack above it while the Pack is open. The Pack's
/// buttons change the profile directly (select, bind, equip, craft); the app reads `hud.pack_open` to know the
/// mouse is free.
/// The game's book, as the Pack calls it: draw it in the room `BookFrame` gives and say what the player asked for.
pub type BookDraw<'a> =
    &'a dyn Fn(&Context, crate::game::BookFrame, &mut Hud, &mut Profile) -> crate::game::BookAct;
/// The game's creative window, drawn in the Pack's place while `Hud::creative_open` is set. The last argument is the
/// Pack's open motion (0 shut to 1 open).
pub type CreativeDraw<'a> = &'a dyn Fn(&Context, &mut Hud, &mut Profile, f32);
/// The creative tab strip in the Pack's gear face: the rectangle it sits in, then the Hud and the profile.
pub type StripDraw<'a> = &'a dyn Fn(&Context, Rect, &mut Hud, &mut Profile);

pub fn show(
    ctx: &Context,
    hud: &mut Hud,
    profile: &mut Profile,
    book: BookDraw,
    creative: CreativeDraw,
    strip: StripDraw,
) {
    let screen = ctx.screen_rect();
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
        // Current health and mana are not tracked yet, so both bars read full at their totals.
        use orvale_core::stats::{colour as stat_colour, totals, Stat};
        let t = totals(profile);
        let (health, defence, mana) = (
            t.get(Stat::Health).max(0.0),
            t.get(Stat::Defense),
            t.get(Stat::Intelligence).max(0.0),
        );
        health::show(
            ctx,
            hotbar_rect(screen),
            health::Bar {
                current: health,
                max: health,
                icon: Stat::Health.icon(),
                fill: stat_colour(Stat::Health),
                fill_hi: [0xF0, 0x7A, 0x6A],
                fill_lo: [0x9A, 0x20, 0x22],
                trough: [0x2A, 0x08, 0x0C],
            },
            health::Counter {
                value: defence,
                icon: Stat::Defense.icon(),
                colour: stat_colour(Stat::Defense),
            },
            health::Bar {
                current: mana,
                max: mana,
                icon: Stat::Intelligence.icon(),
                fill: [0x2E, 0xC4, 0xCC],
                fill_hi: [0x9A, 0xF6, 0xFA],
                fill_lo: [0x1A, 0x80, 0x8C],
                trough: [0x0E, 0x2A, 0x33],
            },
            &hotbar_look(),
        );
    }
    // The Pack plays its open and close motion, so it is drawn while that runs, not only while it is open.
    let dt = ctx.input(|i| i.stable_dt).min(1.0 / 30.0);
    hud.step_pack_motion(dt);
    hud.creative_t.step(dt);
    hud.creative_turn.step(dt);
    // The grid's scroll eases toward its target: about a tenth of the gap per frame at 60 fps.
    let k = (dt * 14.0).min(1.0);
    hud.creative_scroll_pos += (hud.creative_scroll as f32 - hud.creative_scroll_pos) * k;
    if (hud.creative_scroll as f32 - hud.creative_scroll_pos).abs() > 0.001 {
        ctx.request_repaint();
    }
    if hud.pack_motion.moving()
        || hud.book_t.moving()
        || hud.creative_t.moving()
        || hud.creative_turn.moving()
    {
        ctx.request_repaint();
    }
    if hud.pack_open || hud.pack_motion.moving() || hud.creative_open || !hud.creative_t.hidden() {
        // The creative window shows while it is open and while it fades out, so a close never flashes the Pack.
        if hud.creative_open || !hud.creative_t.hidden() {
            let open = hud.creative_t.eased(terrane_ui::motion::out_cubic);
            creative(ctx, hud, profile, open);
        } else {
            pack::show(ctx, hud, profile, book);
            // In Creative mode the Pack's gear face carries the creative tabs, so one click goes back to the grid.
            if hud.creative_mode && hud.pack_motion.shown() && !hud.book_open {
                let panel = pack::panel_rect(ctx.screen_rect());
                strip(ctx, pack::tab_strip(panel), hud, profile);
            }
        }
    }
    update(ctx, hud, profile);
    // The tooltip follows the pointer, or the demo's place for a capture. None while a drag carries its stack.
    if let (Some(stack), None) = (hud.tip.take(), hud.drag.as_ref()) {
        let at = hud
            .tip_at
            .take()
            .or_else(|| ctx.input(|i| i.pointer.latest_pos()));
        if let Some(at) = at {
            if hud.tip_sample {
                draw_tip(
                    ctx,
                    &stack,
                    &orvale_core::gameplay::tip::sample_content(),
                    at,
                    Some(profile),
                );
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
    if let Some(mut d) = hud.drag.take() {
        if !d.held {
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
    let Some(stack) = slots::pick(profile, slot, one) else {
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

/// Clears the bag and fills it with one set of items for an icon sheet: `hud_icons_ore` shows the ore chain's
/// ingots and pickaxes (tiers 3 to 8), `hud_icons_armour` every armour piece from wood to tier 8, `hud_icons_hoe`
/// every hoe from wood to tier 8.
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

/// Clears the bag and fills bag slots 0 to 6 with one item of each rarity, Common to Divine. Hotbar keys 1 to 7 are
/// those slots (the hotbar is the bag's first nine slots). Divine and Mythic come from armour tiers 7 and 6 (gear climbs one rarity a tier).
pub fn rarity_demo(profile: &mut Profile) {
    use orvale_core::gameplay::data;
    const RARE_ITEMS: [&str; 7] = [
        "orvale:oak_log",           // Common
        "orvale:sapling",           // Uncommon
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
        Some(Demo::TipArmour) => show_demo_tip(hud, profile, screen, 6),
        Some(Demo::TipSword) => show_demo_tip(hud, profile, screen, 4),
        Some(Demo::TipStats) => {
            hud.tip_sample = true;
            show_demo_tip(hud, profile, screen, 4);
        }
        Some(Demo::TipChest) => show_demo_tip(hud, profile, screen, 4),
        Some(Demo::TipVerdant) => show_demo_tip(hud, profile, screen, 6),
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
    let dt = ctx.input(|i| i.stable_dt).min(1.0 / 30.0);
    hud.pops.retain_mut(|(_, age)| {
        *age += dt;
        *age < POP_TIME
    });
    let (pointer, released) = ctx.input(|i| (i.pointer.latest_pos(), i.pointer.primary_released()));
    if !hud.creative_open {
        hud.creative_trash = None;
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
    let p = ctx.layer_painter(LayerId::new(Order::Tooltip, Id::new("hud_drag")));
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

/// The tooltip's layout, in egui points: a sharp panel of this width, with these paddings, lines and tags.
const TIP_WIDTH: f32 = 264.0;
const TIP_PAD: f32 = 14.0;
const TIP_NAME_SIZE: f32 = 22.0;
const TIP_LINE_SIZE: f32 = crate::menu::tooltip::LINE_SIZE;
const TIP_LINE_H: f32 = 20.0;
/// A stat row: tall enough for its 2x icon (14 cells at 2 points, with the outline) and its text.
const STAT_ROW_H: f32 = crate::menu::tooltip::ROW_H;
/// The tooltip header: the preview square, the name's size, and the pills' height and text size.
const TIP_HEAD_ICON: f32 = 48.0;
/// The header labels' text size.
const PILL_TEXT: f32 = 13.0;
const TIP_HEAD_H: f32 = TIP_HEAD_ICON;
/// The set bonus label's column (centred "2 PIECES" / "4 PIECES") and the set labels' text size.
const SET_LABEL_COL: f32 = 76.0;
const TIP_SET_SIZE: f32 = 12.5;
const TIP_HEAD_NAME: f32 = 16.0;
const TIP_HEAD_CUT: f32 = 6.0;
/// How far the tooltip sits from the pointer.
const TIP_OFFSET: f32 = 18.0;

/// The tooltip for an empty gear slot: the slot's name, and a line saying nothing is worn there. It uses the same
/// plate and placement as `show_tip`, so a blank slot and an item read as one kind of hover.
pub fn show_empty_tip(ctx: &Context, name: &str, pointer: Pos2) {
    let height = TIP_PAD + TIP_NAME_SIZE + 8.0 + TIP_LINE_H + TIP_PAD;
    let at = follow_pos(
        ctx,
        Id::new("hud_tip_pos"),
        pointer,
        vec2(TIP_WIDTH, height),
        vec2(TIP_OFFSET, TIP_OFFSET),
    );
    let r = Rect::from_min_size(at, vec2(TIP_WIDTH, height));
    let p = ctx.layer_painter(LayerId::new(Order::Tooltip, Id::new("hud_tip")));
    crate::menu::plate::tooltip_plate(&p, r, 1.0, theme::STROKE, theme::STROKE);
    let x = r.left() + TIP_PAD;
    let y = r.top() + TIP_PAD;
    p.text(
        pos2(x, y),
        Align2::LEFT_TOP,
        name,
        display(TIP_NAME_SIZE),
        colour(theme::MUTED),
    );
    p.text(
        pos2(x, y + TIP_NAME_SIZE + 8.0),
        Align2::LEFT_TOP,
        "Empty",
        body(TIP_LINE_SIZE),
        colour(theme::FAINT),
    );
}

/// Draws the tooltip for `stack` beside `pointer`, kept on the screen.
pub fn show_tip(ctx: &Context, stack: &Stack, pointer: Pos2, profile: Option<&Profile>) {
    let Some(c) = tip::content(stack) else { return };
    draw_tip(ctx, stack, &c, pointer, profile);
}

/// Draws the tooltip for `c`, the content of `stack`, beside `pointer`. The stack gives the header's rarity and kind.
fn draw_tip(
    ctx: &Context,
    stack: &Stack,
    c: &orvale_core::gameplay::tip::Content,
    pointer: Pos2,
    profile: Option<&Profile>,
) {
    let rar = rarity::of(stack).colour();
    let screen = ctx.screen_rect();
    let p = ctx.layer_painter(LayerId::new(Order::Tooltip, Id::new("hud_tip")));
    // The panel grows to hold the header row (the name, and the rarity and kind pills beside each other) and any
    // set row that runs wider than the standard width, so nothing spills past the plate's right edge.
    let width = tip_width(&p, stack, c);

    let stats_h = if c.stat_lines.is_empty() {
        0.0
    } else {
        8.0 + c.stat_lines.len() as f32 * STAT_ROW_H
    };
    let set_h = c.set.as_ref().map_or(0.0, |s| {
        10.0 + TIP_LINE_H + STAT_ROW_H * s.rows.len() as f32
    });
    let lines_h = stats_h + c.lines.len() as f32 * TIP_LINE_H + set_h;
    // The header's gap is only needed when lines follow it; a header-only tooltip ends at its pills, not below them.
    let head_gap = if lines_h > 0.0 { 10.0 } else { 0.0 };
    let height = TIP_PAD + TIP_HEAD_H + head_gap + lines_h + TIP_PAD;

    let mut at = pointer + vec2(TIP_OFFSET, TIP_OFFSET);
    if at.x + width > screen.right() {
        at.x = pointer.x - TIP_OFFSET - width;
    }
    if at.y + height > screen.bottom() {
        at.y = pointer.y - TIP_OFFSET - height;
    }
    let r = Rect::from_min_size(at, vec2(width, height));
    let stat_w = width - 2.0 * TIP_PAD;

    // The shared tooltip plate (the shrine tooltip's style), with the outline and inner border in the rarity colour.
    crate::menu::plate::tooltip_plate(&p, r, 1.0, rar, rar);
    crate::menu::plate::stroke_bevel(&p, r, crate::menu::plate::BEVEL, colour(rar));

    let x = r.left() + TIP_PAD;
    let mut y = r.top() + TIP_PAD;
    header(&p, x, y, stack, &c.name, rarity::of(stack));
    y += TIP_HEAD_H + if lines_h > 0.0 { 10.0 } else { 0.0 };
    if !c.stat_lines.is_empty() {
        p.line_segment(
            [pos2(x, y + 2.0), pos2(x + stat_w, y + 2.0)],
            Stroke::new(1.0_f32, colour(theme::RULE)),
        );
        y += 8.0;
    }
    // The stats section: one row per stat, its pixel icon, its name in its colour, a dotted leader, and the amount.
    for (stat, value) in &c.stat_lines {
        let info = stat.info();
        let parts: Vec<_> = c
            .stat_parts
            .iter()
            .filter(|part| part.stat == *stat)
            .collect();
        let amount = amount_segments(*stat, *value, &parts);
        stat_row(
            &p,
            x,
            y,
            stat.icon(),
            x + 32.0,
            info.name,
            colour(orvale_core::profile_page::tint(info.name)),
            &amount,
            x + stat_w,
        );
        y += STAT_ROW_H;
    }
    for line in &c.lines {
        p.text(
            pos2(x, y),
            Align2::LEFT_TOP,
            line,
            body(TIP_LINE_SIZE),
            colour(theme::MUTED),
        );
        y += TIP_LINE_H;
    }
    // The armour set's section: a rule, the set's name in its own colour, then each bonus row. The piece count is
    // gold on every set, and the attribute it raises shows in that attribute's colour, with its icon.
    if let Some(section) = &c.set {
        p.line_segment(
            [pos2(x, y + 3.0), pos2(x + stat_w, y + 3.0)],
            Stroke::new(1.0_f32, colour(theme::RULE)),
        );
        y += 10.0;
        p.text(
            pos2(x, y),
            Align2::LEFT_TOP,
            set_title(section, profile),
            body(TIP_SET_SIZE),
            colour(orvale_core::stats::set_colour(section.key)),
        );
        y += TIP_LINE_H;
        for row in section.rows {
            // The piece label is centred in a fixed column, so every bonus's icon and name line up under it.
            let label = format!("{} PIECES", row.pieces);
            p.text(
                pos2(x + SET_LABEL_COL / 2.0, y),
                Align2::CENTER_TOP,
                &label,
                body(TIP_SET_SIZE),
                colour(theme::GLOW),
            );
            let info = row.stat.info();
            let icon_x = x + SET_LABEL_COL + 4.0;
            let stat_colour = colour(orvale_core::profile_page::tint(info.name));
            let amount = vec![(
                orvale_core::stats::amount_text(row.stat, row.amount),
                stat_colour,
            )];
            stat_row(
                &p,
                icon_x,
                y,
                row.stat.icon(),
                icon_x + 32.0,
                info.name,
                stat_colour,
                &amount,
                x + stat_w,
            );
            y += STAT_ROW_H;
        }
    }
}

/// The tooltip header: a square preview on the left (its background a dark shade of the rarity colour, its border a
/// light shade), and the item's name beside it in the light shade. Under the name, the rarity pill (dark fill, light
/// ink and border, a sparkle on each side for Legendary) and a grey pill with the kind: sword, drill, chestplate.
fn header(p: &Painter, x: f32, y: f32, stack: &Stack, name: &str, rar: Rarity) {
    let base_rgb = rar.colour();
    let dark = mix(base_rgb, [0, 0, 0], 0.62);
    let light = mix(base_rgb, [255, 255, 255], 0.38);
    // The preview is a bevelled frame: a dark fill, a gloss on its top half, a rarity outline and an inner rarity
    // line that follows the bevel.
    let icon = Rect::from_min_size(pos2(x, y), vec2(TIP_HEAD_ICON, TIP_HEAD_ICON));
    crate::menu::plate::fill_bevel(p, icon, TIP_HEAD_CUT, colour(dark));
    let gloss = Rect::from_min_max(
        icon.min + vec2(3.0, 3.0),
        pos2(icon.right() - 3.0, icon.center().y),
    );
    p.rect_filled(gloss, 0.0, Color32::from_white_alpha(20));
    crate::menu::plate::stroke_bevel(p, icon, TIP_HEAD_CUT, colour(light));
    crate::menu::plate::stroke_bevel(p, icon.shrink(3.0), TIP_HEAD_CUT - 2.0, colour(base_rgb));
    crate::hud::model::paint_icon(p, icon.shrink(7.0), stack);

    let tx = x + TIP_HEAD_ICON + 10.0;
    p.text(
        pos2(tx, y - 1.0),
        Align2::LEFT_TOP,
        name,
        display(TIP_HEAD_NAME),
        colour(light),
    );
    // The pills sit under the title and run down to the preview's bottom edge, so the two labels and the preview read
    // as one block.
    let py = y + TIP_HEAD_NAME + 9.0;
    let pill_h = (y + TIP_HEAD_ICON) - py;
    let label = rar.name().to_uppercase();
    let stars = rar >= Rarity::Legendary;
    let rarity_w = header_pill_width(p, &label, stars);
    let rarity_rect = Rect::from_min_size(pos2(tx, py), vec2(rarity_w, pill_h));
    // Rarity ink is near-white with a dark drop shadow, so it stays legible on every rarity fill.
    let ink = mix(base_rgb, [255, 255, 255], 0.9);
    header_pill(p, rarity_rect, &label, base_rgb, ink, dark);
    if stars {
        sparkle(
            p,
            pos2(rarity_rect.left() + 8.0, rarity_rect.center().y),
            colour(light),
        );
        sparkle(
            p,
            pos2(rarity_rect.right() - 8.0, rarity_rect.center().y),
            colour(light),
        );
    }

    let kind = orvale_core::gameplay::kind::kind(stack);
    let kind_w = header_pill_width(p, kind, false);
    let kind_rect = Rect::from_min_size(pos2(rarity_rect.right() + 6.0, py), vec2(kind_w, pill_h));
    header_pill(
        p,
        kind_rect,
        kind,
        [44, 46, 58],
        [232, 234, 242],
        [58, 61, 76],
    );
}

/// The tooltip's width: the standard width, or wider when the header row or a set row needs more room. The header row
/// is the preview, the name, and the rarity and kind pills beside each other. A set row is its label column, its icon,
/// its name and its amount.
fn tip_width(p: &Painter, stack: &Stack, c: &orvale_core::gameplay::tip::Content) -> f32 {
    let rar = rarity::of(stack);
    let label = rar.name().to_uppercase();
    let stars = rar >= Rarity::Legendary;
    let kind = orvale_core::gameplay::kind::kind(stack);
    let name_w = p
        .layout_no_wrap(c.name.clone(), display(TIP_HEAD_NAME), Color32::WHITE)
        .size()
        .x;
    let pills_w = header_pill_width(p, &label, stars) + 6.0 + header_pill_width(p, kind, false);
    let head_w = TIP_PAD + TIP_HEAD_ICON + 10.0 + name_w.max(pills_w) + TIP_PAD;
    let mut need = head_w;
    // A stat row is its icon, its name, a short leader of dots, and its amount (the breakdown included).
    let text_w = |text: &str| {
        p.layout_no_wrap(text.to_string(), body(TIP_LINE_SIZE), Color32::WHITE)
            .size()
            .x
    };
    for (stat, value) in &c.stat_lines {
        let parts: Vec<_> = c
            .stat_parts
            .iter()
            .filter(|part| part.stat == *stat)
            .collect();
        let amount_w: f32 = amount_segments(*stat, *value, &parts)
            .iter()
            .map(|(text, _)| text_w(text))
            .sum();
        let row_w = TIP_PAD + 32.0 + text_w(stat.info().name) + 36.0 + amount_w + TIP_PAD;
        need = need.max(row_w);
    }
    if let Some(section) = &c.set {
        for row in section.rows {
            let amount = orvale_core::stats::amount_text(row.stat, row.amount);
            // The name, then at least a short leader of dots, then the amount: a row never runs into its value.
            let row_w = TIP_PAD
                + SET_LABEL_COL
                + 4.0
                + 32.0
                + text_w(row.stat.info().name)
                + 36.0
                + text_w(&amount)
                + TIP_PAD;
            need = need.max(row_w);
        }
    }
    need.max(TIP_WIDTH).ceil()
}

/// The width of a header label: its text at the label size, the padding, and room for a sparkle each side if starred.
fn header_pill_width(p: &Painter, text: &str, stars: bool) -> f32 {
    let galley = p.layout_no_wrap(text.to_string(), body(PILL_TEXT), Color32::WHITE);
    galley.size().x + 18.0 + if stars { 2.0 * 14.0 } else { 0.0 }
}

/// A header label: a bevelled, shaded pill that fills its rectangle. A gloss lies on its top half, a darker foot
/// sits along its bottom, a light outline runs round the bevel, a base-colour line sits inside it, and the label
/// is drawn with a drop shadow.
fn header_pill(p: &Painter, r: Rect, text: &str, base: Rgb, ink_rgb: Rgb, dark_rgb: Rgb) {
    let cut = 3.0;
    crate::menu::plate::fill_bevel(p, r, cut, colour(dark_rgb));
    let top = Rect::from_min_max(r.min + vec2(2.0, 2.0), pos2(r.right() - 2.0, r.center().y));
    p.rect_filled(top, 0.0, Color32::from_white_alpha(22));
    let foot = Rect::from_min_max(
        pos2(r.left() + 2.0, r.bottom() - 4.0),
        r.max - vec2(2.0, 2.0),
    );
    p.rect_filled(foot, 0.0, Color32::from_black_alpha(46));
    let outline = mix(base, ink_rgb, 0.5);
    crate::menu::plate::stroke_bevel(p, r, cut, colour(outline));
    crate::menu::plate::stroke_bevel(p, r.shrink(2.0), cut - 1.0, colour(base));
    let ink = colour(ink_rgb);
    // A dark shadow one pixel down keeps the label readable on light fills.
    p.text(
        r.center() + vec2(0.0, 1.0),
        Align2::CENTER_CENTER,
        text,
        body(PILL_TEXT),
        Color32::from_black_alpha(200),
    );
    p.text(
        r.center(),
        Align2::CENTER_CENTER,
        text,
        body(PILL_TEXT),
        ink,
    );
}

/// Mixes a colour toward `target` by `t` (0 keeps `base`, 1 is `target`).
fn mix(base: Rgb, target: Rgb, t: f32) -> Rgb {
    let m = |a: u8, b: u8| (a as f32 + (b as f32 - a as f32) * t).round() as u8;
    [
        m(base[0], target[0]),
        m(base[1], target[1]),
        m(base[2], target[2]),
    ]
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
        assert_eq!(
            hud.book_open,
            hud.book_t.shown(),
            "the swap must end on the face that is open"
        );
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
        hud.broke(terrane_core::block::Block::Trunk as u8, [4, 9, -2], 1.0);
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
            "orvale:sapling",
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
        println!(
            "256 drops: {per:.3} ms a frame on the CPU, {} vertices ({} triangles)",
            frame.world.len(),
            frame.world.len() / 3
        );
    }

    #[test]
    fn breaking_stone_drops_stone() {
        let mut hud = Hud::default();
        hud.broke(terrane_core::block::Block::Stone as u8, [0, 5, 0], 1.0);
        assert_eq!(hud.drops.len(), 1);
        assert_eq!(
            hud.drops[0].stack,
            Stack::Material {
                key: "stone",
                count: 1
            }
        );
    }

    #[test]
    fn a_drop_is_picked_up_in_range_after_the_delay() {
        let mut hud = Hud::default();
        let mut profile = fresh_profile();
        hud.spawn(oak_log(1), Vec3::new(10.0, 4.0, 10.0), 0.0);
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
        assert_eq!(
            profile.inventory.count("orvale:oak_log"),
            0,
            "not taken yet"
        );
        hud.pick_up(
            &mut profile,
            Vec3::new(10.5, 4.0, 10.0),
            1.0 + FLY_TIME + 0.01,
        );
        assert!(hud.drops.is_empty());
        assert_eq!(profile.inventory.count("orvale:oak_log"), 1);
    }

    #[test]
    fn a_drop_near_the_player_flies_to_them_on_an_arc() {
        let mut hud = Hud::default();
        let mut profile = fresh_profile();
        hud.spawn(oak_log(1), Vec3::new(10.0, 4.0, 10.0), 0.0);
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
        hud.spawn(oak_log(1), Vec3::new(10.0, 4.0, 10.0), 0.0);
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
        hud.spawn(oak_log(1), Vec3::new(0.0, 0.0, 0.0), 0.0);
        hud.pick_up(&mut profile, Vec3::ZERO, 5.0);
        // Arrival: the bag is full, so the drop stays and goes back to the ground.
        hud.pick_up(&mut profile, Vec3::ZERO, 5.0 + FLY_TIME + 0.01);
        assert_eq!(hud.drops.len(), 1, "a full bag must keep the drop");
        assert!(hud.drops[0].flight.is_none());
        assert!(hud.drops[0].retry_at > 5.0 + FLY_TIME);
    }

    #[test]
    fn dropping_a_slot_takes_one_unit_and_places_it_ahead() {
        let mut hud = Hud::default();
        let mut profile = fresh_profile();
        profile.inventory.add_material("orvale:oak_log", 5).unwrap();
        hud.drop_slot(
            &mut profile,
            0,
            Vec3::new(0.0, 2.0, 0.0),
            Vec3::new(0.0, 0.3, 1.0),
            3.0,
            |spot| spot,
        );
        assert_eq!(profile.inventory.count("orvale:oak_log"), 4);
        assert_eq!(hud.drops.len(), 1);
        assert_eq!(hud.drops[0].ground, Vec3::new(0.0, 2.0, 1.1));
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
            let out = ctx.run(input, |c| show_hotbar(c, &mut hud, &profile));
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

/// Dark version of a colour, for the 1 px drop shadow under text and icons.
/// The set's header: its name, and the worn count when the tooltip knows the profile, e.g. `SLATE (2/4)`.
fn set_title(section: &orvale_core::stats::SetSection, profile: Option<&Profile>) -> String {
    let name = section.name.to_uppercase();
    match profile {
        Some(p) => format!(
            "{name} ({}/{})",
            orvale_core::stats::worn_in_set(p, section.key),
            orvale_core::stats::SET_PIECES
        ),
        None => name,
    }
}

/// The amount of a stat row as coloured segments: the total in the stat's colour, then the bracketed parts when a
/// reforge adds to the item's own line, e.g. `+7 (+6 base, +1 Swift)`. The base is blue, the reforge purple.
fn amount_segments(
    stat: orvale_core::stats::Stat,
    value: f32,
    parts: &[&orvale_core::stats::Part],
) -> Vec<(String, Color32)> {
    use orvale_core::stats::{amount_text, source_colour, Source};
    let tint = colour(orvale_core::profile_page::tint(stat.info().name));
    let total = amount_text(stat, value);
    let mut out: Vec<(String, Color32)> = Vec::new();
    // A stat with more than one part shows each part before the total, in its source's colour: a base or item line in
    // square brackets, a reforge bonus in round brackets. A stat with one part shows its total alone.
    if parts.len() > 1 {
        for part in parts {
            let rgb = source_colour(part.source);
            let c = Color32::from_rgb(rgb[0], rgb[1], rgb[2]);
            let text = match part.source {
                Source::Reforge => format!("({}) ", amount_text(stat, part.value)),
                _ => format!("[{}] ", amount_text(stat, part.value)),
            };
            out.push((text, c));
        }
    }
    out.push((total, tint));
    out
}
