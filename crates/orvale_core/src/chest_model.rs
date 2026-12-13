//! The chest (Dec 2026): a fine-voxel model block with a lid that swings open while its panel is showing.
//!
//! Two parts, so a chest stays a cheap block (the enchanting table's way, `enchant_table`):
//! - The block is a model state: `chest` is the whole chest with its lid shut, `chest_open` is the body alone, open to
//!   the sky (`models::CHEST`). The app swaps one for the other (`Cmd::SetBlock`) while the lid is away from shut.
//! - The lid is a live rig, one part hinged at the back edge, drawn by the app each frame at the angle `Lid::angle`
//!   gives. Opening and closing are eased, never a snap; the lid only moves while a swap has had time to land.
//!
//! The chest faces +z (south): the clasp is on that side, the hinge on the north. One orientation for now.
//!
//! Joint use: ARM_L carries the lid and swings about the hinge (the rig's x axis); nothing else moves.
//! Pure logic and data: no graphics, no clock (the caller passes `dt`). Art is code-generated.

use crate::models::Canvas;
use terrane_core::anim::{Cell, Part, Pose, Rig, ARM_L, JOINTS};
use terrane_core::fine::Voxel;

type Rgb = [u8; 3];

const WOOD: Rgb = [176, 124, 72];
const WOOD_D: Rgb = [138, 94, 76];
const WOOD_L: Rgb = [208, 158, 98];
const IRON: Rgb = [104, 96, 120];
const IRON_D: Rgb = [72, 64, 92];
const GOLD: Rgb = [236, 184, 92];
const INSIDE: Rgb = [92, 62, 66];
const INSIDE_D: Rgb = [60, 42, 58];
const COIN: Rgb = [244, 198, 104];

/// Where the lid hinges, in voxels of the 16 grid: the back edge (z = 1) at the lid's foot (y = 9).
const HINGE_Y: i32 = 9;
const HINGE_Z: i32 = 1;
/// How far the lid opens, in radians (a little past upright, as a real chest's does).
pub const OPEN_ANGLE: f32 = 1.85;
/// Seconds a full open takes, and a full close (a touch quicker, as a lid falls).
pub const OPEN_TIME: f32 = 0.55;
pub const CLOSE_TIME: f32 = 0.45;
/// Seconds the lid waits at shut after the block has asked to swap, so the whole chest is gone before it lifts.
pub const LEAD: f32 = 0.12;
/// Seconds the lid stays drawn, shut, after it lands, so the swap back to the whole chest lands under it.
pub const HOLD: f32 = 0.35;
/// The drawn lid is this much bigger than the block's own, so it covers the block's lid in the frames they overlap.
pub const COVER: f32 = 1.012;

/// The chest's body: wood planks bound in iron, a lock plate on the front. `open` hollows the top out (the lid's
/// place), with a dark inside and a few coins on the floor.
pub(crate) fn body(open: bool) -> Canvas {
    let mut c = Canvas::default();
    // Closed, the body is solid to its top; open, it is a tray: solid to y = 5, then walls two voxels thick.
    let top = if open { 5 } else { 8 };
    c.fill((1, 14), (0, top), (1, 14), WOOD);
    // Plank joints, a darker row about a third and two thirds up, round every side.
    for y in [2, 5] {
        c.fill((1, 14), (y, y), (1, 14), WOOD_D);
    }
    c.fill((1, 14), (0, 0), (1, 14), WOOD_D);
    if open {
        // The floor at y = 6, then walls up to y = 8: wood outside, dark lining one voxel in, a pale rim.
        c.fill((1, 14), (6, 6), (1, 14), WOOD);
        c.fill((3, 12), (6, 6), (3, 12), INSIDE_D);
        for y in 7..=8 {
            let (outer, rim) = (WOOD, WOOD_L);
            c.fill((1, 14), (y, y), (1, 1), if y == 8 { rim } else { outer });
            c.fill((1, 14), (y, y), (14, 14), if y == 8 { rim } else { outer });
            c.fill((1, 1), (y, y), (1, 14), if y == 8 { rim } else { outer });
            c.fill((14, 14), (y, y), (1, 14), if y == 8 { rim } else { outer });
            c.fill((2, 13), (y, y), (2, 2), INSIDE);
            c.fill((2, 13), (y, y), (13, 13), INSIDE);
            c.fill((2, 2), (y, y), (2, 13), INSIDE);
            c.fill((13, 13), (y, y), (2, 13), INSIDE);
        }
        c.fill((2, 13), (6, 6), (2, 13), INSIDE);
        c.fill((3, 12), (6, 6), (3, 12), INSIDE_D);
        // A little treasure on the floor.
        for (x, z) in [(5, 6), (6, 6), (9, 8), (8, 9), (6, 10), (10, 5)] {
            c.set(x, 7, z, COIN);
        }
    }
    // The iron bands: two straps on the front, two on the back, wrapped round the sides.
    for x in [3, 4, 11, 12] {
        c.fill((x, x), (0, top + if open { 3 } else { 0 }), (14, 14), IRON);
        c.fill((x, x), (0, top + if open { 3 } else { 0 }), (1, 1), IRON);
    }
    c.fill((1, 14), (0, 0), (1, 1), IRON_D);
    // The lock plate and its keyhole, front and centre.
    c.fill((7, 8), (5, 8), (14, 14), IRON_D);
    c.fill((7, 8), (7, 8), (14, 14), GOLD);
    c
}

/// The lid: a barrel top, three voxels of full width and two narrower courses on top, with iron straps over it and a
/// gold clasp that drops over the lock on the front.
pub(crate) fn lid() -> Canvas {
    let mut c = Canvas::default();
    c.fill((1, 14), (9, 11), (1, 14), WOOD);
    c.fill((1, 14), (12, 12), (2, 13), WOOD);
    c.fill((1, 14), (13, 13), (3, 12), WOOD_L);
    // A darker plank line down the lid's side faces.
    c.fill((1, 14), (10, 10), (1, 14), WOOD_D);
    // The foot of the lid, an iron edge all the way round.
    c.fill((1, 14), (9, 9), (1, 14), IRON_D);
    for x in [3, 4, 11, 12] {
        c.fill((x, x), (9, 11), (14, 14), IRON);
        c.fill((x, x), (9, 11), (1, 1), IRON);
        c.fill((x, x), (12, 12), (2, 13), IRON);
        c.fill((x, x), (13, 13), (3, 12), IRON);
    }
    // The clasp, over the lock plate.
    c.fill((7, 8), (8, 11), (14, 14), GOLD);
    c.fill((7, 8), (11, 11), (14, 14), IRON_D);
    c
}

/// The whole chest, lid shut: the model of the block `chest`.
pub(crate) fn closed() -> Canvas {
    let mut c = body(false);
    for v in lid().done() {
        c.set(v.x as i32, v.y as i32, v.z as i32, v.rgb);
    }
    c
}

/// The model of the block `chest_open`: the body alone, open.
pub(crate) fn open_body() -> Canvas {
    body(true)
}

fn cells(voxels: Vec<Voxel>) -> Vec<Cell> {
    voxels
        .into_iter()
        .map(|v| Cell {
            p: [v.x as i16 - 8, v.y as i16, v.z as i16 - 8],
            rgb: [v.rgb[0], v.rgb[1], v.rgb[2]],
        })
        .collect()
}

/// The lid as a rig: one part on the left arm joint, pivoting at the hinge. A model unit is a sixteenth of a block,
/// and the model's origin is the middle of the cell's floor, so the feet go at `(x + 0.5, y, z + 0.5)`.
pub fn rig() -> Rig {
    let mut pivots = [[0.0f32; 3]; JOINTS];
    pivots[ARM_L] = [0.0, HINGE_Y as f32, (HINGE_Z - 8) as f32];
    Rig {
        parts: vec![Part {
            joint: ARM_L,
            cells: cells(lid().done()),
        }],
        pivots,
        scale: 1.0 / 16.0,
    }
}

fn smoother(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * t * (t * (t * 6.0 - 15.0) + 10.0)
}

/// One chest's lid. Keep one per chest that is open or has just been.
#[derive(Clone, Copy, Debug, Default)]
pub struct Lid {
    /// How far the swing has gone, 0 shut to 1 open (before easing).
    progress: f32,
    /// Whether the lid is wanted open (the panel is showing).
    want: bool,
    /// Seconds waited at shut for the swap to the lidless block.
    lead: f32,
    /// Seconds left of the shut hold after a close.
    hold: f32,
}

impl Lid {
    /// Advances by `dt` seconds; `want_open` says whether the chest's panel is showing.
    pub fn step(&mut self, dt: f32, want_open: bool) {
        let dt = dt.clamp(0.0, 0.5);
        self.want = want_open;
        if want_open {
            if self.progress > 0.0 || self.hold > 0.0 {
                // The block is already the lidless one.
                self.lead = LEAD;
                self.hold = 0.0;
            } else if self.lead < LEAD {
                self.lead += dt;
                return;
            }
            self.progress = (self.progress + dt / OPEN_TIME).min(1.0);
        } else if self.progress > 0.0 {
            self.progress = (self.progress - dt / CLOSE_TIME).max(0.0);
            if self.progress == 0.0 {
                self.hold = HOLD;
            }
        } else if self.hold > 0.0 {
            self.hold = (self.hold - dt).max(0.0);
        } else {
            self.lead = 0.0;
        }
    }

    /// Whether the block should be the lidless one: the lid is wanted, away from shut, or still landing.
    pub fn block_open(&self) -> bool {
        self.want || self.progress > 0.0 || self.hold > 0.0
    }

    /// Whether the live lid is drawn (it is whenever the block is the lidless one).
    pub fn drawn(&self) -> bool {
        self.block_open()
    }

    /// The lid's angle in radians: 0 shut, `OPEN_ANGLE` fully up. Eased at both ends, with a small overshoot on the way
    /// up that settles, so it reads as a weight arriving.
    pub fn angle(&self) -> f32 {
        let e = smoother(self.progress);
        // A hump near the end of the open, gone at both rests.
        let settle = (self.progress * std::f32::consts::PI).sin().powi(2) * 0.04 * e;
        OPEN_ANGLE * e + settle
    }

    /// Where the lid has gone, 0 to 1, eased: for a filmstrip or a sound.
    pub fn openness(&self) -> f32 {
        smoother(self.progress)
    }

    /// The pose to draw the lid with.
    pub fn pose(&self, quarter: u8) -> Pose {
        // The rig is drawn facing south; a quarter turn per step carries the clasp to west, north, east
        // (`models::chest_quarter`), the way `Canvas::turned` turns the block's model.
        let mut p = Pose {
            facing: std::f32::consts::FRAC_PI_2 * (1.0 + (quarter % 4) as f32),
            ..Pose::default()
        };
        p.joints[ARM_L].swing = self.angle();
        p
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(l: &mut Lid, want: bool, secs: f32) {
        let steps = (secs / 0.016) as usize;
        for _ in 0..steps {
            l.step(0.016, want);
        }
    }

    #[test]
    fn a_lid_waits_for_the_swap_then_opens_then_closes_and_holds() {
        let mut l = Lid::default();
        assert!(!l.block_open());
        l.step(0.016, true);
        // Wanted open: the block swaps now, the lid has not lifted yet.
        assert!(l.block_open());
        assert_eq!(l.angle(), 0.0);
        run(&mut l, true, 1.0);
        assert!((l.angle() - OPEN_ANGLE).abs() < 1e-3);
        run(&mut l, false, 0.2);
        assert!(l.angle() > 0.0 && l.angle() < OPEN_ANGLE);
        run(&mut l, false, 0.5);
        assert_eq!(l.angle(), 0.0);
        assert!(
            l.block_open(),
            "holds shut while the whole chest comes back"
        );
        run(&mut l, false, 0.6);
        assert!(!l.block_open());
    }

    #[test]
    fn the_swing_is_smooth_and_never_jumps() {
        let mut l = Lid::default();
        let mut last = 0.0f32;
        for _ in 0..200 {
            l.step(0.016, true);
            let a = l.angle();
            assert!(
                (a - last).abs() < 0.2,
                "a frame moved the lid {} rad",
                (a - last).abs()
            );
            last = a;
        }
    }

    #[test]
    fn reopening_during_the_hold_needs_no_new_lead() {
        let mut l = Lid::default();
        run(&mut l, true, 1.0);
        run(&mut l, false, 0.5);
        assert!(l.hold > 0.0);
        l.step(0.016, true);
        assert!(l.angle() > 0.0);
    }

    #[test]
    fn the_models_fit_the_grid_and_the_closed_chest_is_body_plus_lid() {
        let closed = closed().done().len();
        let lid = lid().done().len();
        let body = body(false).done().len();
        assert!(closed >= lid.max(body));
        assert!(!open_body().done().is_empty());
        assert_eq!(rig().parts.len(), 1);
    }
}
