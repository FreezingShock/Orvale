//! The game's HUD: the hotbar, the Pack (E), dropped items and pickup.
//!
//! Game code, so it lives in the app and not in the engine. It reads `orvale::gameplay` for the bag, the hotbar
//! and rarity, draws the hotbar and the Pack with egui (`show`), and draws drops and the player preview as
//! figures and cubes (`draw_drops`, `draw_preview`). Nothing here touches the world directly: a block that
//! breaks reaches it through `Msg::Broke`, and a drop leaves the world through pickup.

mod craft;
pub mod fps;
pub mod item_title;
mod model;
pub(crate) mod pack;
pub(crate) mod preview;

use crate::actor::Frame;
use crate::menu::look;
use egui::{
    pos2, vec2, Align2, Color32, Context, FontFamily, FontId, Id, Painter, Rect, Sense, Stroke,
    StrokeKind,
};
use glam::Vec3;
use orvale::gameplay::inventory::{Stack, HOTBAR_SIZE};
use orvale::gameplay::item::Gear;
use orvale::gameplay::loot;
use orvale::gameplay::profile::Profile;
use orvale::gameplay::rarity::{self, Rarity};
use orvale::theme::{self, Rgb};
use std::f32::consts::FRAC_PI_2;

/// A dropped item cannot be picked up for this long after it lands, so a drop is not taken straight back.
pub const PICKUP_DELAY: f32 = 0.6;
/// How near (across the ground, in blocks) the player must be for a drop to fly to them.
pub const ATTRACT_RANGE: f32 = 2.5;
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
/// The slot colour, the darkest tone under a slot. Blue-purple, never black.
const SLOT: Rgb = [0x16, 0x1A, 0x2C];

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

/// The HUD's state. The bag, hotbar and equipment are in the `Profile`, which the app owns.
#[derive(Default)]
pub struct Hud {
    /// The Pack is open (E). While it is, the mouse is free and the world does not dig.
    pub pack_open: bool,
    pub drops: Vec<Drop>,
    /// The bag slot selected in the Pack; Q drops from it while the Pack is open.
    pub selected: usize,
    /// Where the Pack's head-look points, from -1 to 1 on each axis, or `None` when the pointer is off the window.
    pub look_at: Option<[f32; 2]>,
    pub preview: preview::Preview,
    /// Hides the HUD. Set in capture mode for every preset that is not a `hud_*` one, so the scenery shots stay as they were.
    pub hidden: bool,
    /// Sample drops a capture asked for, as (eye, forward), waiting until the terrain under them has arrived.
    pub demo_drops: Option<(Vec3, Vec3)>,
    /// The crafting window is open (from the Pack's crafting button).
    pub craft_open: bool,
    /// How far the crafting window has slid in, from 0 (just opened) to 1 (in place).
    pub craft_t: f32,
    /// What the crafting search bar holds.
    pub craft_search: String,
    /// The last craft failed, so the window says why.
    pub craft_failed: bool,
    /// The 2 by 2 crafting grid: the material kind placed in each cell, `None` when empty.
    pub grid: [Option<&'static str>; 4],
    /// The screen this frame, in egui points. Set by `show`.
    pub screen: Option<Rect>,
    /// The Pack's clear cutout, where the dwarf stands, in egui points. Set by the Pack while it is open.
    pub preview_rect: Option<Rect>,
    /// True while the hotbar is drawn under the glass (the Pack is open and glass is on). Set by the app each frame.
    pub under_glass: bool,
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
    let _ = profile.inventory.add_material("oak_log", 64);
    let _ = profile.inventory.add_material("sap", 9);
    let _ = profile.inventory.add_material("sapling", 4);
    let _ = profile.inventory.add_material("gem_dust", 2);
    let mut axe = Gear::new("oak_axe");
    axe.prefix = Some("swift");
    let _ = profile.inventory.add_gear(axe);
    let _ = profile.inventory.add_gear(Gear::new("hearth_cloak"));
    let _ = profile.inventory.add_gear(Gear::new("seedling_charm"));
    // The axe sits in bag slot 4: hotbar key 3 points there. The cloak and charm are worn.
    // Three logs and some sap in the 2 by 2 grid, so the output shows the axe the bag can make.
    hud.grid = [
        Some("oak_log"),
        Some("oak_log"),
        Some("oak_log"),
        Some("sap"),
    ];
    profile.hotbar.bind(2, 4);
    profile.hotbar.select(2);
    hud.selected = 4;

    let _ = profile.equip(5);
    let _ = profile.equip(6);
    hud.demo_drops = drops.then_some((eye, forward));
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
            key: "oak_log",
            count: 1,
        },
        at(3.0, -1.0),
        0.0,
    );
    hud.spawn(
        Stack::Material {
            key: "gem_dust",
            count: 1,
        },
        at(3.2, 0.0),
        0.0,
    );
    hud.spawn(Stack::Gear(Gear::new("hearth_cloak")), at(2.8, 1.1), 0.0);
}

impl Hud {
    /// A block was broken at `cell`. The material it gives (if any) lands where it was.
    pub fn broke(&mut self, block: u8, cell: [i32; 3], now: f32) {
        if let Some(key) = loot::material_for_block(block, cell) {
            let ground = Vec3::new(cell[0] as f32 + 0.5, cell[1] as f32, cell[2] as f32 + 0.5);
            self.spawn(Stack::Material { key, count: 1 }, ground, now);
        }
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
            let step = Vec3::new(forward.x, 0.0, forward.z).normalize_or_zero() * 1.1;
            self.spawn(stack, floor(feet + step), now);
        }
    }

    /// Moves the drops near the player into the bag. A drop within `ATTRACT_RANGE` flies to the player's centre
    /// along a curve and is taken when it arrives. A full bag turns it away, and it lands again.
    pub fn pick_up(&mut self, profile: &mut Profile, feet: Vec3, now: f32) {
        let centre = feet + Vec3::Y * (terrane_core::player::HEIGHT * 0.5);
        self.drops.retain_mut(|d| {
            if now - d.born < PICKUP_DELAY {
                return true;
            }
            if let Some(flight) = d.flight.as_mut() {
                flight.to = centre;
                if now - flight.start < FLY_TIME {
                    return true;
                }
                if profile.inventory.add_stack(d.stack.clone()).is_ok() {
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

    /// Adds this frame's drops to the actor frame: each a small spinning model that hovers and bobs, a glow
    /// ring in its rarity colour, and a soft shadow on the ground under it.
    pub fn draw_drops(&self, frame: &mut Frame, now: f32) {
        for d in &self.drops {
            let bob = (now * 2.4 + d.phase).sin();
            let hover = HOVER + 0.09 * bob;
            let spin = now * 1.8 + d.phase;
            let (s, c) = spin.sin_cos();
            // A drop in flight is drawn on its curve; the shadow stays where it lay.
            let base = match d.flight {
                Some(f) => f.position(now),
                None => d.ground + Vec3::Y * hover,
            };
            let rar = rarity::of(&d.stack);
            let rgb = rar.colour();
            frame.blob(d.ground, 0.22 - 0.03 * (hover - 0.5), 0.4);
            for (off, colour) in model::voxels(&d.stack) {
                let x = off[0] * c - off[2] * s;
                let z = off[0] * s + off[2] * c;
                frame.cube(
                    base + Vec3::new(x, off[1], z),
                    model::CUBE,
                    colour,
                    255,
                    true,
                );
            }
            // Sparkles on a ring, turning the other way, in the rarity colour.
            for i in 0..4 {
                let a = -spin + i as f32 * FRAC_PI_2;
                let p = base + Vec3::new(a.cos() * 0.3, 0.0, a.sin() * 0.3);
                frame.cube(p, 0.06, rgb, 255, true);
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

/// Paints one slot: its well, its item (icon, count and rarity border), the selection ring, and its key number.
pub fn paint_slot(
    p: &Painter,
    r: Rect,
    stack: Option<&Stack>,
    selected: bool,
    key: Option<usize>,
    hovered: bool,
) {
    let well = if hovered { theme::HAZE } else { SLOT };
    p.rect_filled(r, 0.0, colour(well));
    // A dark inner ring under the outline gives each cell a bevelled edge, the way the Hearthbook's sprites have one.
    p.rect_stroke(
        r.shrink(1.0),
        0.0,
        Stroke::new(1.0_f32, colour(theme::NIGHT)),
        StrokeKind::Inside,
    );
    p.rect_stroke(
        r,
        0.0,
        Stroke::new(1.0_f32, colour(theme::RULE)),
        StrokeKind::Inside,
    );
    if let Some(stack) = stack {
        let rar = rarity::of(stack);
        if rar != Rarity::Common {
            p.rect_stroke(
                r,
                0.0,
                Stroke::new(2.0_f32, colour(rar.colour())),
                StrokeKind::Inside,
            );
        }
        paint_stack(p, r, stack);
    }
    if selected {
        p.rect_stroke(
            r.expand(1.0),
            0.0,
            Stroke::new(2.0_f32, colour(theme::EMBER)),
            StrokeKind::Outside,
        );
    }
    if let Some(k) = key {
        p.text(
            r.left_top() + vec2(4.0, 2.0),
            Align2::LEFT_TOP,
            k.to_string(),
            body(14.0),
            colour(if selected {
                theme::FIRST_LIGHT
            } else {
                theme::MUTED
            }),
        );
    }
}

/// An item's icon and its stack count, centred in a hotbar or bag cell. The icon has a hard shadow and a dark
/// outline.
fn paint_stack(p: &Painter, r: Rect, stack: &Stack) {
    // The icon is centred in its cell, with a hard shadow and a dark outline.
    let icon = Rect::from_center_size(r.center() - vec2(0.0, 1.0), vec2(32.0, 32.0));
    p.rect_filled(icon.translate(vec2(0.0, 3.0)), 0.0, colour(SLOT));
    p.rect_filled(icon, 0.0, colour(model::colour(stack)));
    p.rect_stroke(
        icon,
        0.0,
        Stroke::new(1.0_f32, colour(theme::NIGHT)),
        StrokeKind::Outside,
    );
    if let Stack::Material { count, .. } = stack {
        if *count > 1 {
            p.text(
                r.right_bottom() + vec2(-4.0, -2.0),
                Align2::RIGHT_BOTTOM,
                count.to_string(),
                body(14.0),
                colour(theme::CREAM),
            );
        }
    }
}

/// The hotbar along the bottom of the screen, with the selected key raised.
pub fn hotbar(ctx: &Context, profile: &Profile) {
    hotbar_in(ctx, profile, false);
}

/// The hotbar drawn under the glass while the Pack is open. It has no outline and no frame, so it blurs with the
/// rest of the screen, and the raised selected cell is the only sign of the selection.
pub fn hotbar_under(ctx: &Context, profile: &Profile) {
    hotbar_in(ctx, profile, true);
}

fn hotbar_in(ctx: &Context, profile: &Profile, plain: bool) {
    const SLOT_PX: f32 = 56.0;
    const GAP: f32 = 6.0;
    let width = HOTBAR_SIZE as f32 * SLOT_PX + (HOTBAR_SIZE as f32 - 1.0) * GAP;
    egui::Area::new(Id::new("hud_hotbar"))
        .anchor(Align2::CENTER_BOTTOM, [0.0, -12.0])
        .interactable(false)
        .fade_in(false)
        .show(ctx, |ui| {
            let (rect, _) = ui.allocate_exact_size(vec2(width, SLOT_PX + 8.0), Sense::hover());
            let p = ui.painter();
            let selected = profile.hotbar.selected();
            for k in 0..HOTBAR_SIZE {
                let top = if k == selected { 0.0 } else { 8.0 };
                let x = rect.left() + k as f32 * (SLOT_PX + GAP);
                let r = Rect::from_min_size(pos2(x, rect.top() + top), vec2(SLOT_PX, SLOT_PX));
                let stack = profile
                    .hotbar
                    .binding(k)
                    .and_then(|s| profile.inventory.get(s));
                if plain {
                    paint_slot_plain(p, r, stack, k == selected, Some(k + 1));
                } else {
                    paint_slot(p, r, stack, k == selected, Some(k + 1), false);
                }
            }
        });
}

/// A hotbar cell under the glass: the well, the item and the key number, with no outline, rarity frame or
/// selection frame.
fn paint_slot_plain(
    p: &Painter,
    r: Rect,
    stack: Option<&Stack>,
    selected: bool,
    key: Option<usize>,
) {
    p.rect_filled(r, 0.0, colour(SLOT));
    if let Some(stack) = stack {
        paint_stack(p, r, stack);
    }
    if let Some(k) = key {
        p.text(
            r.left_top() + vec2(4.0, 2.0),
            Align2::LEFT_TOP,
            k.to_string(),
            body(14.0),
            colour(if selected {
                theme::FIRST_LIGHT
            } else {
                theme::MUTED
            }),
        );
    }
}

/// Everything the HUD draws this frame: the hotbar, and the Pack above it while the Pack is open. The Pack's
/// buttons change the profile directly (select, bind, equip, craft); the app reads `hud.pack_open` to know the
/// mouse is free.
pub fn show(ctx: &Context, hud: &mut Hud, profile: &mut Profile) {
    let screen = ctx.screen_rect();
    hud.look_at = ctx.input(|i| i.pointer.hover_pos()).map(|p| {
        [
            (p.x / screen.width()) * 2.0 - 1.0,
            (p.y / screen.height()) * 2.0 - 1.0,
        ]
    });
    hud.screen = Some(screen);
    hud.preview_rect = None;
    if !hud.under_glass {
        hotbar(ctx, profile);
    }
    if hud.pack_open {
        pack::show(ctx, hud, profile);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use orvale::gameplay::item::Gear;

    fn oak_log(count: u32) -> Stack {
        Stack::Material {
            key: "oak_log",
            count,
        }
    }

    #[test]
    fn breaking_a_trunk_drops_a_log_on_its_cell() {
        let mut hud = Hud::default();
        hud.broke(terrane_core::block::Block::Trunk as u8, [4, 9, -2], 1.0);
        assert_eq!(hud.drops.len(), 1);
        assert_eq!(hud.drops[0].stack, oak_log(1));
        assert_eq!(hud.drops[0].ground, Vec3::new(4.5, 9.0, -1.5));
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
        assert_eq!(profile.inventory.count("oak_log"), 0, "not taken yet");
        hud.pick_up(
            &mut profile,
            Vec3::new(10.5, 4.0, 10.0),
            1.0 + FLY_TIME + 0.01,
        );
        assert!(hud.drops.is_empty());
        assert_eq!(profile.inventory.count("oak_log"), 1);
    }

    #[test]
    fn a_drop_two_blocks_away_flies_to_the_player_on_an_arc() {
        let mut hud = Hud::default();
        let mut profile = fresh_profile();
        hud.spawn(oak_log(1), Vec3::new(10.0, 4.0, 10.0), 0.0);
        // Two blocks off: inside the attraction range, so it flies.
        let feet = Vec3::new(12.0, 4.0, 10.0);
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
    fn a_full_bag_turns_a_flying_drop_away_and_it_waits_to_retry() {
        let mut hud = Hud::default();
        let mut profile = fresh_profile();
        for slot in 0..orvale::gameplay::inventory::DEFAULT_SLOTS {
            profile
                .inventory
                .set_slot(slot, Some(Stack::Gear(Gear::new("oak_axe"))));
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
        profile.inventory.add_material("oak_log", 5).unwrap();
        hud.drop_slot(
            &mut profile,
            0,
            Vec3::new(0.0, 2.0, 0.0),
            Vec3::new(0.0, 0.3, 1.0),
            3.0,
            |spot| spot,
        );
        assert_eq!(profile.inventory.count("oak_log"), 4);
        assert_eq!(hud.drops.len(), 1);
        assert_eq!(hud.drops[0].ground, Vec3::new(0.0, 2.0, 1.1));
    }

    #[test]
    fn the_preview_eases_toward_the_pointer_without_snapping() {
        let mut p = preview::Preview::default();
        let first = p.step(Some([1.0, 0.0]), 0.0, 0.0);
        let later = p.step(Some([1.0, 0.0]), 0.0, 0.05);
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
