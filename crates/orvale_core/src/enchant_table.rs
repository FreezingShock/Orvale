//! The enchanting table (Dec 2026): a dark stone table with a red cloth top and a diamond at each corner, and a book
//! that floats above it. The book bobs, turns to face the player, opens its covers as they come near, flutters a page
//! while it is open, and closes again as they walk away.
//!
//! Two parts, so the table stays a cheap block:
//! - The table is a fine-voxel model block (`table`, drawn by the prop layer like the anvil; `models::TABLE`).
//! - The book is a live figure: a `terrane_core::anim::Rig` built from the joints the creatures share (`rig`), posed
//!   each frame by `Book::step` and `Book::pose` and drawn by the app (`terrane_app::tables`). Only tables near the
//!   camera cost anything: a table registry fed by the mesher (`Registry`) says where they are.
//!
//! Joint use (a book is not a body, so the joints are borrowed): TORSO turns the whole book to show its cover when it
//! is closed, ARM_L and ARM_R are the two leaves (cover and pages) hinged at the spine, HEAD is the page that turns.
//!
//! Pure logic and data: no graphics, no clock (the caller passes `dt` and the time). Art is code-generated.

use crate::models::Canvas;
use std::collections::HashSet;
use std::f32::consts::PI;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;
use terrane_core::anim::{Cell, Part, Pose, Rig, ARM_L, ARM_R, HEAD, JOINTS, TORSO};

type Rgb = [u8; 3];

// The table. Dark stone with a blue-purple shade (never black), a red cloth, gold trim and cyan diamonds.
const STONE: Rgb = [0x4A, 0x44, 0x6E];
const STONE_D: Rgb = [0x38, 0x33, 0x58];
const STONE_L: Rgb = [0x66, 0x5F, 0x92];
const CLOTH: Rgb = [0xB0, 0x2E, 0x48];
const CLOTH_D: Rgb = [0x84, 0x20, 0x3C];
const CLOTH_L: Rgb = [0xCE, 0x4A, 0x5A];
const GOLD: Rgb = [0xE8, 0xB4, 0x58];
const GEM: Rgb = [0x5C, 0xD8, 0xEC];
const GEM_L: Rgb = [0xC4, 0xF6, 0xFF];
const GEM_D: Rgb = [0x34, 0x9C, 0xC4];

/// The table's height in sixteenths of a block: the cloth is its top, the gems stand above it.
pub const TABLE_TOP: i32 = 12;

/// The table on a 16 grid: a footed pedestal, a stone slab under a red cloth with gold trim and a gold sigil, and a
/// diamond on each corner.
pub(crate) fn table() -> Canvas {
    let mut c = Canvas::default();
    // The foot: a wide plinth with its corners cut, then a stepped collar.
    c.fill((0, 15), (0, 1), (1, 14), STONE_D);
    c.fill((1, 14), (0, 1), (0, 15), STONE_D);
    c.fill((1, 14), (1, 1), (1, 14), STONE);
    c.fill((3, 12), (2, 2), (3, 12), STONE_L);
    // The column: eight-sided, with a carved diamond on each face.
    c.fill((4, 11), (3, 5), (4, 11), STONE);
    c.fill((5, 10), (3, 5), (3, 12), STONE);
    c.fill((3, 12), (3, 5), (5, 10), STONE);
    for (x, z) in [(7, 3), (8, 3), (7, 12), (8, 12)] {
        c.fill((x, x), (3, 5), (z, z), STONE_L);
    }
    for (x, z) in [(3, 7), (3, 8), (12, 7), (12, 8)] {
        c.fill((x, x), (3, 5), (z, z), STONE_L);
    }
    c.set(7, 4, 3, GOLD);
    c.set(8, 4, 12, GOLD);
    c.set(3, 8, 4, GOLD);
    c.set(12, 7, 4, GOLD);
    // The slab under the cloth, wider than the column, with a lighter lip.
    c.fill((1, 14), (6, 6), (1, 14), STONE_D);
    c.fill((0, 15), (7, 7), (0, 15), STONE);
    // The cloth hangs a little over the slab: a deep red apron with a gold hem, then the top.
    c.fill((0, 15), (8, 9), (0, 15), CLOTH_D);
    for k in 0..16 {
        for (x, z) in [(k, 0), (k, 15), (0, k), (15, k)] {
            c.set(x, 8, z, GOLD);
        }
    }
    c.fill((0, 15), (10, 10), (0, 15), CLOTH);
    c.fill((1, 14), (10, 10), (1, 14), CLOTH_D);
    c.fill((2, 13), (10, 10), (2, 13), CLOTH);
    c.fill((4, 11), (10, 10), (4, 11), CLOTH_L);
    // The sigil in the middle: a gold ring around a dark red eye.
    c.fill((5, 10), (10, 10), (5, 10), GOLD);
    c.fill((6, 9), (10, 10), (6, 9), CLOTH_D);
    c.fill((7, 8), (10, 10), (7, 8), CLOTH_L);
    // A diamond on each corner, tapering to a point, with a bright facet.
    for (cx, cz) in [(0, 0), (14, 0), (0, 14), (14, 14)] {
        c.fill((cx, cx + 1), (11, 12), (cz, cz + 1), GEM);
        c.fill((cx, cx + 1), (11, 11), (cz, cz + 1), GEM_D);
        c.set(cx + (cx / 14), 13, cz + (cz / 14), GEM_L);
        let (fx, fz) = (if cx == 0 { 1 } else { 0 }, if cz == 0 { 1 } else { 0 });
        c.set(cx + fx, 12, cz + fz, GEM_L);
    }
    c
}

// The book.
const COVER: Rgb = [0x5C, 0x3E, 0x9A];
const COVER_D: Rgb = [0x44, 0x2E, 0x78];
const PAGE: Rgb = [0xF2, 0xE4, 0xC0];
/// The turning page: brighter and warmer than the stacks, so its shaded side reads cream, not grey.
const PAGE_L: Rgb = [0xFF, 0xC8, 0x96];
const PAGE_D: Rgb = [0xD8, 0xC4, 0x9A];
/// The writing: pale cyan lines that glow (drawn unlit), so the book reads as magical at night.
pub const RUNE: Rgb = [0x7C, 0xD6, 0xF0];
/// Colours the book draws without shading.
pub const GLOW: [Rgb; 1] = [RUNE];

/// Where the leaves hinge, in model units: the middle of the spine. The book's middle is the origin.
const HINGE_Z: f32 = -3.0;
/// How far each leaf opens from the closed book, in radians (the V is twice this).
pub const OPEN_ANGLE: f32 = 1.22;

fn cell(p: [i16; 3], rgb: Rgb) -> Cell {
    Cell { p, rgb }
}

/// One leaf: a cover on the outside and a block of pages inside it, `side` -1 for the left leaf (cells at x < 0) and
/// +1 for the right. Hinged at x = 0, z = `HINGE_Z`; its cells run from the spine toward +z.
fn leaf(side: i16) -> Vec<Cell> {
    let mut out = Vec::new();
    // x of the cover and of the page block, by side.
    let (cover_x, page_x) = if side < 0 { (-2, -1) } else { (1, 0) };
    for y in 0..8 {
        for z in -3..3 {
            out.push(cell(
                [cover_x, y, z],
                if y == 0 || y == 7 { COVER_D } else { COVER },
            ));
        }
    }
    // The pages sit inside the cover's rim.
    for y in 1..7 {
        for z in -3..2 {
            // Short lines of writing, a gap between each.
            let writing = (y == 2 && (-2..=0).contains(&z))
                || (y == 4 && (-2..=1).contains(&z) && z != -1)
                || (y == 5 && z == -2);
            let rgb = if writing {
                RUNE
            } else if z == 1 {
                PAGE_D
            } else {
                PAGE
            };
            out.push(cell([page_x, y, z], rgb));
        }
    }
    // A gold clasp and corner caps on the cover, so the closed book shows an emblem.
    for (y, z, rgb) in [
        (3, -1, GOLD),
        (4, -1, GOLD),
        (3, 0, GOLD),
        (4, 0, GOLD),
        (0, 2, GOLD),
        (7, 2, GOLD),
        (0, -3, GOLD),
        (7, -3, GOLD),
    ] {
        if let Some(c) = out.iter_mut().find(|c| c.p == [cover_x, y, z]) {
            c.rgb = rgb;
        }
    }
    out
}

/// The page that turns: one sheet beside the pages, hinged at the same spine.
fn flipper() -> Vec<Cell> {
    let mut out = Vec::new();
    for y in 1..7 {
        for z in -3..2 {
            out.push(cell([-1, y, z], if z == 1 { PAGE } else { PAGE_L }));
        }
    }
    out
}

/// The book as a rig: parts for the spine, the two leaves and the turning page, one model unit a tenth of a block.
pub fn rig() -> Rig {
    let mut spine = Vec::new();
    for y in 0..8 {
        for x in -2..2 {
            spine.push(cell(
                [x, y, -4],
                if y == 0 || y == 7 { COVER_D } else { COVER },
            ));
        }
    }
    for (x, y) in [(-1, 3), (0, 3), (-1, 4), (0, 4)] {
        if let Some(c) = spine.iter_mut().find(|c| c.p == [x, y, -4]) {
            c.rgb = GOLD;
        }
    }
    let mut pivots = [[0.0f32; 3]; JOINTS];
    pivots[ARM_L] = [0.0, 0.0, HINGE_Z];
    pivots[ARM_R] = [0.0, 0.0, HINGE_Z];
    pivots[HEAD] = [0.0, 0.0, HINGE_Z];
    Rig {
        parts: vec![
            Part {
                joint: TORSO,
                cells: spine,
            },
            Part {
                joint: ARM_L,
                cells: leaf(-1),
            },
            Part {
                joint: ARM_R,
                cells: leaf(1),
            },
            Part {
                joint: HEAD,
                cells: flipper(),
            },
        ],
        pivots,
        scale: 0.085,
    }
}

/// Closer to the table than this (blocks, eye to book), the book opens.
pub const OPEN_AT: f32 = 4.5;
/// Further than this, it closes again. The gap keeps it from flickering at the edge.
pub const CLOSE_AT: f32 = 6.0;
/// Within this many blocks the book turns to look at the player; further off it drifts slowly.
pub const FACE_AT: f32 = 14.0;
/// Seconds a full open or close takes.
pub const OPEN_TIME: f32 = 0.9;
/// Seconds between page turns, and how long a turn takes.
const FLIP_EVERY: f32 = 3.4;
const FLIP_TIME: f32 = 0.85;
/// The book's rest height over the table's top, in blocks, and the bob's size.
pub const HOVER: f32 = 0.42;
const BOB: f32 = 0.045;

fn smoother(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * t * (t * (t * 6.0 - 15.0) + 10.0)
}

/// The shortest turn from `from` to `to`, in radians.
fn turn_between(from: f32, to: f32) -> f32 {
    (to - from + PI).rem_euclid(2.0 * PI) - PI
}

/// One book's animation state. Keep one per table.
#[derive(Clone, Copy, Debug)]
pub struct Book {
    /// How far the open or close has gone, 0 closed to 1 open (before easing).
    progress: f32,
    /// Whether it is opening (true) or closing (false).
    opening: bool,
    /// The way it faces, as `Pose::facing`.
    yaw: f32,
    /// A per-table offset so neighbouring books do not bob together.
    phase: f32,
    /// Seconds into the page-turn cycle (a rest, then a turn).
    flip_clock: f32,
    /// Which side the turning page rests on: true on the right leaf.
    flip_right: bool,
}

impl Book {
    /// A book at a table cell: the cell sets its bob phase; `facing` is its first yaw.
    pub fn new(cell: [i32; 3], facing: f32) -> Book {
        let h = (cell[0].wrapping_mul(73856093)
            ^ cell[1].wrapping_mul(19349663)
            ^ cell[2].wrapping_mul(83492791)) as u32;
        Book {
            progress: 0.0,
            opening: false,
            yaw: facing,
            phase: (h % 1000) as f32 / 1000.0 * 2.0 * PI,
            flip_clock: (h / 1000 % 340) as f32 / 100.0,
            flip_right: h.is_multiple_of(2),
        }
    }

    /// Advances by `dt` seconds. `dist` is the distance from the eye to the book; `want_yaw` is the facing that looks
    /// at the player, from the table.
    pub fn step(&mut self, dt: f32, dist: f32, want_yaw: f32) {
        let dt = dt.clamp(0.0, 0.5);
        if dist < OPEN_AT {
            self.opening = true;
        } else if dist > CLOSE_AT {
            self.opening = false;
        }
        let dir = if self.opening { 1.0 } else { -1.0 };
        self.progress = (self.progress + dir * dt / OPEN_TIME).clamp(0.0, 1.0);
        if dist < FACE_AT {
            // Chase the player: fast when far from the aim, slowing as it arrives (and a touch quicker when open).
            let k = 1.0 - (-dt * if self.opening { 4.5 } else { 3.0 }).exp();
            self.yaw += turn_between(self.yaw, want_yaw) * k;
        } else {
            self.yaw += 0.12 * dt;
        }
        self.yaw = self.yaw.rem_euclid(2.0 * PI);
        if self.progress > 0.99 {
            self.flip_clock += dt;
            if self.flip_clock > FLIP_EVERY + FLIP_TIME {
                self.flip_clock -= FLIP_EVERY + FLIP_TIME;
                self.flip_right = !self.flip_right;
            }
        }
    }

    /// How open it is, 0 to 1, eased.
    pub fn openness(&self) -> f32 {
        smoother(self.progress)
    }

    /// The pose at `time` seconds.
    pub fn pose(&self, time: f32) -> Pose {
        let open = self.openness();
        let mut p = Pose {
            facing: self.yaw,
            ..Pose::default()
        };
        let t = time + self.phase;
        // Float: a slow bob, a little higher when open, with a faint sway and nod.
        p.lift = HOVER + 0.04 * open + BOB * (t * 1.55).sin() + 0.012 * (t * 3.1).sin();
        p.lean = -(0.28 + 0.5 * open) + 0.05 * (t * 1.1).sin();
        p.bank = 0.04 * (t * 0.9 + 1.3).sin();
        // Closed, the book turns to show its cover; opening swings the covers apart as it squares up.
        p.joints[TORSO].twist = (1.0 - open) * (PI * 0.5);
        // The leaves breathe a little while open.
        let breathe = 0.035 * (t * 2.1).sin() * open;
        let a = OPEN_ANGLE * open + breathe;
        p.joints[ARM_L].twist = -a;
        p.joints[ARM_R].twist = a;
        // The page that turns: rests lifted off the pages on one side, sweeps across to the other, and rests there.
        let rest = 0.78 * OPEN_ANGLE * open;
        let side = if self.flip_right { 1.0 } else { -1.0 };
        let c = self.flip_clock - FLIP_EVERY;
        p.joints[HEAD].twist = if c > 0.0 {
            side * rest * (1.0 - 2.0 * smoother(c / FLIP_TIME))
        } else {
            side * rest
        };
        p
    }
}

impl Default for Book {
    fn default() -> Book {
        Book::new([0, 0, 0], 0.0)
    }
}

/// Where the tables are: the mesher notes each table it finds while it scans a chunk for placed props, and the app
/// asks for the ones near the camera and checks the block is still there (a table that was broken, or whose chunk
/// has gone, is skipped, so a stale entry costs one lookup and draws nothing).
pub struct Registry;

static CELLS: Mutex<Option<HashSet<[i32; 3]>>> = Mutex::new(None);
static COUNT: AtomicUsize = AtomicUsize::new(0);

impl Registry {
    /// Notes `cell` when `block` is the enchanting table.
    pub fn note(block: terrane_core::block::BlockId, cell: [i32; 3]) {
        if !crate::models::is_table(block) {
            return;
        }
        let mut g = CELLS.lock().unwrap();
        let set = g.get_or_insert_with(HashSet::new);
        set.insert(cell);
        COUNT.store(set.len(), Ordering::Relaxed);
    }

    /// The tables within `radius` blocks (horizontally) of `at`. One atomic read when no table exists anywhere.
    pub fn near(at: [f32; 3], radius: f32) -> Vec<[i32; 3]> {
        if COUNT.load(Ordering::Relaxed) == 0 {
            return Vec::new();
        }
        let g = CELLS.lock().unwrap();
        let Some(set) = g.as_ref() else {
            return Vec::new();
        };
        set.iter()
            .copied()
            .filter(|c| {
                let (dx, dz) = (c[0] as f32 + 0.5 - at[0], c[2] as f32 + 0.5 - at[2]);
                dx * dx + dz * dz <= radius * radius
            })
            .collect()
    }

    /// Forgets `cell` (the app found no table there).
    pub fn forget(cell: [i32; 3]) {
        let mut g = CELLS.lock().unwrap();
        if let Some(set) = g.as_mut() {
            set.remove(&cell);
            COUNT.store(set.len(), Ordering::Relaxed);
        }
    }
}

/// Where the lab stands (`TERRANE_TABLE_LAB=1`): a platform far from spawn, for the captures and the walk script.
pub const LAB_BASE: [i32; 3] = [512, 180, 1536];

/// The lab: a stone platform with a row of tables, one on its own at the near end for the walk-up, and a wall of
/// stone behind for the contrast.
pub fn lab_cells() -> Vec<([i32; 3], terrane_core::block::BlockId)> {
    lab_cells_for(std::env::var("TERRANE_TABLE_LAB").is_ok_and(|v| v == "stress"))
}

/// `stress`: a hundred tables in ten rows of ten, two blocks apart, for timing what the books cost.
pub fn lab_cells_for(stress: bool) -> Vec<([i32; 3], terrane_core::block::BlockId)> {
    use crate::blocks::REGISTRY;
    let id = |n: &str| REGISTRY.id_of(n).expect(n);
    let (stone, cobble, table) = (id("cobble"), id("stone"), id("enchanting_table"));
    let [bx, by, bz] = LAB_BASE;
    let at = |x: i32, y: i32, z: i32| [bx + x, by + y, bz + z];
    let mut out = Vec::new();
    for x in -10..=10 {
        for z in -14..=6 {
            out.push((at(x, 0, z), if (x + z) % 2 == 0 { stone } else { cobble }));
        }
    }
    for x in -10..=10 {
        for y in 1..=5 {
            out.push((at(x, y, -14), cobble));
        }
    }
    for x in [-6, -3, 0, 3, 6] {
        out.push((at(x, 1, -8), table));
    }
    out.push((at(0, 1, -2), table));
    if stress {
        for i in 0..10 {
            for j in 0..10 {
                out.push((at(-9 + i * 2, 1, -12 + j), table));
            }
        }
    }
    out
}

/// Capture views of the lab: (name, eye, yaw, pitch). The first two look at the same table, close (open) and far
/// (closed).
pub fn lab_views() -> Vec<(&'static str, [f32; 3], f32, f32)> {
    let [bx, by, bz] = LAB_BASE;
    let look = |name, e: [f32; 3], t: [f32; 3]| {
        let (dx, dy, dz) = (t[0] - e[0], t[1] - e[1], t[2] - e[2]);
        let eye = [bx as f32 + e[0], by as f32 + e[1], bz as f32 + e[2]];
        (name, eye, dz.atan2(dx), dy.atan2(dx.hypot(dz)))
    };
    vec![
        look("table_lab_near", [0.5, 2.9, 1.5], [0.5, 2.0, -1.5]),
        look("table_lab_far", [0.5, 3.4, 8.5], [0.5, 2.0, -1.5]),
        look("table_lab_row", [0.5, 3.0, -3.2], [0.5, 2.0, -8.5]),
        look("table_lab_side", [3.8, 2.5, -0.6], [0.5, 2.0, -1.5]),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(book: &mut Book, secs: f32, dist: f32, yaw: f32) {
        let steps = (secs * 60.0) as usize;
        for _ in 0..steps {
            book.step(1.0 / 60.0, dist, yaw);
        }
    }

    #[test]
    fn the_table_model_fits_its_grid_and_has_its_parts() {
        let v = table().done();
        assert!(!v.is_empty());
        // Four diamonds, red cloth, gold trim.
        let has = |c: Rgb| v.iter().any(|v| v.rgb == c);
        assert!(has(GEM) && has(CLOTH) && has(GOLD) && has(STONE));
        let top = v.iter().map(|v| v.y).max().unwrap();
        assert!(i32::from(top) >= TABLE_TOP);
    }

    #[test]
    fn the_book_has_every_part_and_none_is_empty() {
        let r = rig();
        assert_eq!(r.parts.len(), 4);
        assert!(r.parts.iter().all(|p| !p.cells.is_empty()));
        assert!(r.height() < 1.0, "the book is under a block tall");
    }

    #[test]
    fn it_opens_when_the_player_comes_near_and_closes_when_they_leave() {
        let mut b = Book::new([3, 4, 5], 0.0);
        run(&mut b, 1.0, 20.0, 0.0);
        assert_eq!(b.openness(), 0.0, "far: closed");
        run(&mut b, 0.4, 3.0, 0.0);
        let mid = b.openness();
        assert!(mid > 0.0 && mid < 1.0, "part way: {mid}");
        run(&mut b, 1.0, 3.0, 0.0);
        assert_eq!(b.openness(), 1.0);
        // Between the two distances it stays as it was (no flicker at the edge).
        run(&mut b, 1.0, 5.2, 0.0);
        assert_eq!(b.openness(), 1.0);
        run(&mut b, 1.5, 9.0, 0.0);
        assert_eq!(b.openness(), 0.0);
    }

    #[test]
    fn the_open_and_close_are_eased_with_no_jump_between_frames() {
        let mut b = Book::new([0, 0, 0], 0.0);
        let mut last = b.openness();
        let mut biggest = 0.0f32;
        let mut speeds = Vec::new();
        for _ in 0..80 {
            b.step(1.0 / 60.0, 2.0, 0.0);
            let o = b.openness();
            biggest = biggest.max(o - last);
            speeds.push(o - last);
            last = o;
        }
        assert!(biggest < 0.05, "no frame jumps: {biggest}");
        // Slow at the start, faster in the middle, slow at the end.
        assert!(speeds[2] < speeds[27] && speeds[50] > speeds[53]);
    }

    #[test]
    fn it_turns_to_face_the_player_the_short_way() {
        let mut b = Book::new([0, 0, 0], 0.1);
        // From 0.1 to -0.1 + 2 pi is a tiny turn the short way, not a full circle.
        run(&mut b, 0.5, 3.0, 2.0 * PI - 0.1);
        let off = turn_between(b.yaw, -0.1).abs();
        assert!(off < 0.12, "{off}");
        run(&mut b, 3.0, 3.0, 2.5);
        assert!(turn_between(b.yaw, 2.5).abs() < 0.01);
    }

    #[test]
    fn the_pose_is_continuous_and_the_book_floats_above_the_table() {
        let mut b = Book::new([1, 2, 3], 0.0);
        let mut last = b.pose(0.0);
        for i in 0..400 {
            let near = if i > 60 && i < 260 { 3.0 } else { 9.0 };
            b.step(1.0 / 60.0, near, 0.7);
            let p = b.pose(i as f32 / 60.0);
            assert!(p.lift > 0.2 && p.lift < 0.7, "lift {}", p.lift);
            for j in [TORSO, ARM_L, ARM_R, HEAD] {
                let d = (p.joints[j].twist - last.joints[j].twist).abs();
                assert!(d < 0.12, "joint {j} jumps {d} at frame {i}");
            }
            last = p;
        }
    }

    #[test]
    fn a_page_turns_while_open_and_rests_when_closed() {
        let mut b = Book::new([0, 0, 0], 0.0);
        run(&mut b, 1.5, 2.0, 0.0);
        let mut seen = Vec::new();
        for i in 0..(8.0 * 60.0) as usize {
            b.step(1.0 / 60.0, 2.0, 0.0);
            seen.push(b.pose(i as f32 / 60.0).joints[HEAD].twist);
        }
        let (lo, hi) = seen
            .iter()
            .fold((f32::MAX, f32::MIN), |(l, h), &v| (l.min(v), h.max(v)));
        assert!(hi - lo > 1.0, "the page sweeps: {lo}..{hi}");
        let mut c = Book::new([0, 0, 0], 0.0);
        run(&mut c, 2.0, 20.0, 0.0);
        let p = c.pose(1.0);
        assert_eq!(p.joints[HEAD].twist, p.joints[ARM_L].twist);
    }

    #[test]
    fn the_registry_returns_only_nearby_tables() {
        let table = crate::blocks::REGISTRY.id_of("enchanting_table").unwrap();
        Registry::note(table, [28800, 4, 28800]);
        Registry::note(table, [28900, 4, 28800]);
        Registry::note(1, [28801, 4, 28800]);
        let near = Registry::near([28800.0, 4.0, 28800.0], 10.0);
        assert!(near.contains(&[28800, 4, 28800]));
        assert!(!near.contains(&[28900, 4, 28800]), "too far");
        assert!(!near.contains(&[28801, 4, 28800]), "stone is not a table");
        Registry::forget([28800, 4, 28800]);
        Registry::forget([28900, 4, 28800]);
        assert!(Registry::near([28800.0, 4.0, 28800.0], 10.0).is_empty());
    }
}
