//! The spawn village: the content of the landmark at the origin. A stone disc with a cairn and a well,
//! seven buildings of five kinds (cottages, a tavern, a smithy, a chapel, a barn), winding paths,
//! lanterns, fences, flower beds and a cart.
//!
//! Every block is a pure function of its offset from spawn and the seed, so a chunk draws only its own
//! part and never reads a neighbour. Coordinates: `dx` east, `dz` south, `dy` up from the plaza ground,
//! where `dy` 0 is the top block of the ground. Blocks only: props are block-sized until the engine has
//! a fine-voxel layer (see docs/engine/ENGINE_NOTES.md).
//!
//! This is Orvale content: the spawn plaza that the engine gives its ground. The engine receives it through
//! `terrane_core::content::SpawnContent` (`WorldPlan::with_spawn`), so the engine never names it (docs/game/GAME.md).
use terrane_core::{
    block::Block as B,
    content::SpawnContent,
    noise::{fbm, rand},
    salt,
};

/// The spawn plaza's content, for `WorldPlan::with_spawn`.
pub static SPAWN: Spawn = Spawn;

/// The village as the spawn plaza's `SpawnContent`. It forwards to the free functions below.
pub struct Spawn;

impl SpawnContent for Spawn {
    fn height(&self) -> i32 {
        HEIGHT
    }
    fn block(&self, dx: i32, dy: i32, dz: i32, seed: u64) -> Option<B> {
        block(dx, dy, dz, seed)
    }
    fn surface(&self, dx: i32, dz: i32, seed: u64) -> Option<B> {
        surface(dx, dz, seed)
    }
    fn source(&self) -> &'static str {
        include_str!("village.rs")
    }
}

/// Radius of the stone disc around the cairn. Past it, paths and grass take over.
const DISC: f32 = 13.0;
/// Where a house path meets the outer edge of the disc.
const DISC_EDGE: f32 = 14.0;
/// The highest block above the plaza ground. Nothing is drawn above it (checked by a test).
pub const HEIGHT: i32 = 20;

/// One building. Its door faces the plaza whatever its turn, so `rot` is set by hand for each one:
/// the number of quarter turns (`turn`) that point the door (local -z) at the origin.
struct House {
    /// Centre of the footprint, in blocks from spawn.
    cx: i32,
    cz: i32,
    /// Footprint in blocks, before the turn.
    w: i32,
    d: i32,
    /// Wall height above the ground.
    wall: i32,
    walls: B,
    roof: B,
    /// Pitched along the width (gable ends) rather than hipped on all four sides.
    gable: bool,
    floor: B,
    /// Warm lanterns in the front windows.
    lit: bool,
    /// A second floor at dy 4, with a belt course round the walls.
    two: bool,
    /// Open front, a hearth and a chimney.
    smithy: bool,
    /// A three-block bell tower outside the back corner.
    tower: bool,
    /// Quarter turns that point the door at the plaza.
    rot: i32,
    /// Stone path to the door (true) or a dirt path (false).
    stone_path: bool,
}

/// The seven buildings. Placement is hand-set so they read as a loose village, not a grid.
const HOUSES: [House; 7] = [
    // Tavern: two storeys, slate-red tile gable, warm windows. Door to the east.
    House {
        cx: -22,
        cz: -8,
        w: 9,
        d: 7,
        wall: 7,
        walls: B::Plank,
        roof: B::Tile,
        gable: true,
        floor: B::Plank,
        lit: true,
        two: true,
        smithy: false,
        tower: false,
        rot: 1,
        stone_path: true,
    },
    // Smithy: stone walls, open front, hearth and chimney. Door to the south.
    House {
        cx: 8,
        cz: -24,
        w: 7,
        d: 6,
        wall: 4,
        walls: B::Stone,
        roof: B::DarkStone,
        gable: true,
        floor: B::Cobble,
        lit: false,
        two: false,
        smithy: true,
        tower: false,
        rot: 2,
        stone_path: true,
    },
    // Chapel: marble walls, a dark hipped roof and a bell tower. Door to the west.
    House {
        cx: 24,
        cz: -14,
        w: 6,
        d: 8,
        wall: 6,
        walls: B::Marble,
        roof: B::DarkStone,
        gable: false,
        floor: B::Plank,
        lit: true,
        two: false,
        smithy: false,
        tower: true,
        rot: 3,
        stone_path: true,
    },
    // Plaster cottage: white walls, thatch gable. Door to the north.
    House {
        cx: 16,
        cz: 16,
        w: 5,
        d: 6,
        wall: 4,
        walls: B::Birch,
        roof: B::Thatch,
        gable: true,
        floor: B::Plank,
        lit: true,
        two: false,
        smithy: false,
        tower: false,
        rot: 0,
        stone_path: false,
    },
    // Timber cottage: plank walls, tile hip. Door to the north.
    House {
        cx: -14,
        cz: 20,
        w: 6,
        d: 5,
        wall: 4,
        walls: B::Plank,
        roof: B::Tile,
        gable: false,
        floor: B::Plank,
        lit: true,
        two: false,
        smithy: false,
        tower: false,
        rot: 0,
        stone_path: false,
    },
    // Small cottage: white walls, tile gable, dark windows. Door to the east.
    House {
        cx: -30,
        cz: 12,
        w: 4,
        d: 5,
        wall: 3,
        walls: B::Birch,
        roof: B::Tile,
        gable: true,
        floor: B::Plank,
        lit: false,
        two: false,
        smithy: false,
        tower: false,
        rot: 1,
        stone_path: false,
    },
    // Barn: tall plank walls, thatch gable, dark windows. Door to the west.
    House {
        cx: 27,
        cz: 14,
        w: 7,
        d: 6,
        wall: 6,
        walls: B::Plank,
        roof: B::Thatch,
        gable: true,
        floor: B::Plank,
        lit: false,
        two: false,
        smithy: false,
        tower: false,
        rot: 3,
        stone_path: false,
    },
];

/// The well, in the plaza's north-west half.
const WELL: (i32, i32) = (-7, 6);
/// Lantern posts: a trunk of three, then a lantern on top.
const LANTERNS: [(i32, i32); 8] = [
    (-4, -10),
    (7, -9),
    (11, 4),
    (-11, -1),
    (-18, -2),
    (3, 20),
    (21, -4),
    (13, -22),
];
/// Barrels: a trunk two blocks high.
const BARRELS: [(i32, i32); 4] = [(-16, -4), (-15, -4), (-5, -26), (-4, -25)];
/// Flower beds, inclusive rectangles at dy 1: x0, x1, z0, z1.
const FLOWER_BEDS: [(i32, i32, i32, i32); 2] = [(12, 13, 13, 15), (-18, -16, 13, 14)];
/// Low fences, from one end to the other, axis-aligned.
const FENCES: [((i32, i32), (i32, i32)); 3] = [
    ((-9, 13), (-9, 24)),
    ((-9, 24), (-18, 24)),
    ((-30, -15), (-16, -15)),
];

/// The block that tops the spawn plaza's flat ground at a column, or None where the plaza leaves it alone.
/// `dx` and `dz` are offsets from spawn. The landmark pass and the column top both use this, so the paving
/// shows at every level of detail: the coarse levels never sample the ground layer (`dy` 0) on their own.
pub fn surface(dx: i32, dz: i32, seed: u64) -> Option<B> {
    ground(dx, 0, dz, seed)
}

/// Where the spawn camera starts: in the middle of the village, a few blocks south-west of the cairn on the
/// flat plaza, looking at the cairn. Returns the eye position, and the yaw and pitch (radians) that look at it.
pub fn spawn_view(ground: f32) -> ([f32; 3], f32, f32) {
    let eye = [-4.0f32, ground + 14.0, -4.0];
    let target = [0.0f32, ground + 4.0, 0.0];
    let (dx, dy, dz) = (target[0] - eye[0], target[1] - eye[1], target[2] - eye[2]);
    let yaw = dz.atan2(dx);
    let pitch = dy.atan2((dx * dx + dz * dz).sqrt());
    (eye, yaw, pitch)
}

/// The block at an offset from spawn, or None where the plaza leaves the ground or air alone.
/// Only called for the spawn landmark (see `gen::landmark_block`).
pub fn block(dx: i32, dy: i32, dz: i32, seed: u64) -> Option<B> {
    if dy < 0 {
        return None;
    }
    if let Some(b) = cairn(dx, dy, dz, seed) {
        return Some(b);
    }
    if let Some(b) = well(dx, dy, dz) {
        return Some(b);
    }
    for h in HOUSES.iter() {
        if let Some(b) = house(h, dx, dy, dz) {
            return Some(b);
        }
    }
    if let Some(b) = props(dx, dy, dz, seed) {
        return Some(b);
    }
    ground(dx, dy, dz, seed)
}

/// Quarter turn of (x, z), `r` times. One turn maps the door direction (0, -1) to east (1, 0).
fn turn(x: i32, z: i32, r: i32) -> (i32, i32) {
    let (mut x, mut z) = (x, z);
    for _ in 0..r % 4 {
        (x, z) = (-z, x);
    }
    (x, z)
}

impl House {
    /// The point one block in front of the door, where its path ends.
    fn front(&self) -> (i32, i32) {
        let (u, v) = turn(0, -(self.d / 2) - 1, self.rot);
        (self.cx + u, self.cz + v)
    }
}

/// The stacked stone cairn at the centre. Its lantern on top is the landmark's marker.
/// The cairn's six stepped tiers (layers 4 to 9), bottom to top: (half-width in blocks, largest |dx| + |dz|).
/// The corner limit cuts the corners of the wide tiers, and leaves the top tiers as full squares: a cut top
/// tier would stick out single-block arms, which read as spikes. See `cairn`.
const CAIRN_TIERS: [(i32, i32); 6] = [(3, 5), (3, 5), (2, 3), (2, 3), (1, 2), (1, 2)];

fn cairn(dx: i32, dy: i32, dz: i32, seed: u64) -> Option<B> {
    let r = ((dx * dx + dz * dz) as f32).sqrt();
    if (1..=3).contains(&dy) && r < 4.5 {
        return Some(B::Marble);
    }
    if (4..=9).contains(&dy) {
        // Each pair of layers steps in by one block, so every step is a flat ledge. The wide tiers have their
        // corners cut, so the diagonal sight lines into the plaza stay open. The old round tiers left
        // single-block spikes at the rim.
        let (half, corner) = CAIRN_TIERS[(dy - 4) as usize];
        if dx.abs().max(dz.abs()) <= half && dx.abs() + dz.abs() <= corner {
            return Some(
                if rand(seed ^ salt::VILLAGE_CAIRN, dx + dy * 7, dz - dy * 5) < 0.5 {
                    B::Stone
                } else {
                    B::Cobble
                },
            );
        }
    }
    if dy == 10 && r < 1.0 {
        return Some(B::Lantern);
    }
    None
}

/// A well with a stone ring, a water pool, two posts and a small plank roof.
fn well(dx: i32, dy: i32, dz: i32) -> Option<B> {
    let (x, z) = (dx - WELL.0, dz - WELL.1);
    let r2 = x * x + z * z;
    if r2 <= 1 && dy == 0 {
        return Some(B::Water);
    }
    if (2..=4).contains(&r2) && (dy == 0 || dy == 1) {
        return Some(B::Stone);
    }
    if r2 == 4 && (x == 0 || z == 0) && (2..=3).contains(&dy) {
        return Some(B::Trunk);
    }
    if r2 <= 5 && dy == 4 {
        return Some(B::Plank);
    }
    None
}

/// One house: floor, walls, windows and door, then its roof. Returns None for air.
fn house(h: &House, dx: i32, dy: i32, dz: i32) -> Option<B> {
    let (u, v) = turn(dx - h.cx, dz - h.cz, (4 - h.rot) % 4);
    let (lx, lz) = (u + h.w / 2, v + h.d / 2);
    if h.tower && (h.w..h.w + 3).contains(&lx) && (h.d - 3..h.d).contains(&lz) {
        return tower(h.wall, dy, lx - h.w, lz - (h.d - 3));
    }
    if lx < -1 || lx > h.w || lz < -1 || lz > h.d || dy < 0 {
        return None;
    }
    let inside = lx >= 0 && lx < h.w && lz >= 0 && lz < h.d;
    if dy == 0 {
        return if inside { Some(h.floor) } else { None };
    }
    // The roof is one block thick, stepping up from the eaves to the ridge.
    let t = if h.gable {
        (lz + 1).min(h.d - lz)
    } else {
        (lx + 1).min(h.w - lx).min(lz + 1).min(h.d - lz)
    };
    let rh = h.wall + 1 + t;
    if h.smithy && inside && lx == h.w - 2 && lz == h.d - 2 {
        // The hearth: a glowing forge at the floor, a chimney stack above it.
        if dy == 1 {
            return Some(B::Lantern);
        }
        return if dy <= h.wall + 6 {
            Some(B::Stone)
        } else {
            None
        };
    }
    if h.smithy && inside && lx == 2 && lz == 2 && dy == 1 {
        return Some(B::DarkStone);
    }
    if !inside {
        return if dy == rh { Some(h.roof) } else { None };
    }
    if dy <= h.wall {
        if lx == 0 || lx == h.w - 1 || lz == 0 || lz == h.d - 1 {
            return wall(h, lx, lz, dy);
        }
        return if h.two && dy == 4 {
            Some(h.floor)
        } else {
            None
        };
    }
    if dy == rh {
        return Some(h.roof);
    }
    if dy < rh && h.gable && (lx == 0 || lx == h.w - 1) {
        // The triangle of a gable end.
        return Some(h.walls);
    }
    None
}

/// One wall block at height `dy` (1 to the wall top). Door, windows, plinth, timber and belts.
fn wall(h: &House, lx: i32, lz: i32, dy: i32) -> Option<B> {
    let front = lz == 0;
    let corner = (lx == 0 || lx == h.w - 1) && (lz == 0 || lz == h.d - 1);
    if h.smithy && front && (lx - h.w / 2).abs() <= 1 {
        // The open front: only the beam over it.
        return if dy == h.wall { Some(B::Trunk) } else { None };
    }
    let door = front && lx == h.w / 2;
    if door && dy <= 2 {
        return None;
    }
    if door && dy == 3 {
        return Some(B::Trunk);
    }
    if dy == 1 {
        return Some(B::Cobble);
    }
    if dy == h.wall || corner {
        return Some(B::Trunk);
    }
    if h.two && dy == 4 {
        return Some(B::Trunk);
    }
    let window_col = front && (lx == 1 || lx == h.w - 2);
    let side_window = !front && (lx == 0 || lx == h.w - 1) && lz == h.d / 2;
    if (window_col || side_window) && (dy == 2 || (h.two && dy == 5)) {
        // A lit house keeps its lantern in the window; a dark one has glass, set in the timber frame.
        return if h.lit {
            Some(B::Lantern)
        } else {
            Some(B::Glass)
        };
    }
    Some(h.walls)
}

/// The bell tower: marble shaft, a dark cap, and a lantern at the top. `x` and `z` run 0 to 2.
fn tower(wall: i32, dy: i32, x: i32, z: i32) -> Option<B> {
    if dy < 1 {
        return None;
    }
    let edge = x == 0 || x == 2 || z == 0 || z == 2;
    let centre = x == 1 && z == 1;
    let top = wall + 12;
    if dy > top {
        return None;
    }
    if dy <= wall + 7 {
        if !edge {
            return None;
        }
        return Some(if (x == 0 || x == 2) && (z == 0 || z == 2) {
            B::Trunk
        } else {
            B::Marble
        });
    }
    if dy <= wall + 9 {
        return Some(B::DarkStone);
    }
    if dy == wall + 10 {
        return if edge { Some(B::DarkStone) } else { None };
    }
    if dy == wall + 11 {
        return if centre { Some(B::DarkStone) } else { None };
    }
    if centre {
        Some(B::Lantern)
    } else {
        None
    }
}

/// Props at ground level and just above it: lantern posts, barrels, a bench, a cart, a hay stack,
/// flower beds and fences.
fn props(dx: i32, dy: i32, dz: i32, seed: u64) -> Option<B> {
    for &(x, z) in LANTERNS.iter() {
        if (dx, dz) == (x, z) {
            if (1..=3).contains(&dy) {
                return Some(B::Trunk);
            }
            if dy == 4 {
                return Some(B::Lantern);
            }
        }
    }
    for &(x, z) in BARRELS.iter() {
        if (dx, dz) == (x, z) && (1..=2).contains(&dy) {
            return Some(B::Trunk);
        }
    }
    // Bench: a plank seat on two trunk legs.
    if dz == -14 && (-9..=-7).contains(&dx) {
        if dy == 1 {
            return Some(B::Plank);
        }
        if dy == 0 && (dx == -9 || dx == -7) {
            return Some(B::Trunk);
        }
    }
    // Cart: a plank bed on four wheels.
    if (19..=21).contains(&dx) && (23..=24).contains(&dz) && dy == 1 {
        return Some(B::Plank);
    }
    let wheel = matches!((dx, dz), (19, 22) | (21, 22) | (19, 25) | (21, 25));
    if wheel && dy == 1 {
        return Some(B::Trunk);
    }
    // Hay stack: a two-block square with one block on top.
    if (31..=32).contains(&dx) && (6..=7).contains(&dz) && dy == 1 {
        return Some(B::Thatch);
    }
    if (dx, dz) == (31, 6) && dy == 2 {
        return Some(B::Thatch);
    }
    for &(x0, x1, z0, z1) in FLOWER_BEDS.iter() {
        if (x0..=x1).contains(&dx) && (z0..=z1).contains(&dz) && dy == 1 {
            let r = rand(seed ^ salt::VILLAGE_ROCK, dx, dz);
            return if r < 0.35 {
                Some(B::Rose)
            } else if r < 0.6 {
                Some(B::Wheat)
            } else {
                None
            };
        }
    }
    for &(a, b) in FENCES.iter() {
        if let Some(bl) = fence(dx, dy, dz, a, b) {
            return Some(bl);
        }
    }
    None
}

/// A fence along an axis-aligned line: posts every three blocks, plank rails at dy 1.
fn fence(dx: i32, dy: i32, dz: i32, a: (i32, i32), b: (i32, i32)) -> Option<B> {
    let (p, q, s, s0, s1) = if a.0 == b.0 {
        (dx, a.0, dz, a.1.min(b.1), a.1.max(b.1))
    } else {
        (dz, a.1, dx, a.0.min(b.0), a.0.max(b.0))
    };
    if p != q || s < s0 || s > s1 {
        return None;
    }
    if (1..=2).contains(&dy) && ((s - s0) % 3 == 0 || s == s1) {
        return Some(B::Birch);
    }
    if dy == 1 {
        return Some(B::Plank);
    }
    None
}

/// Where the stone disc's edge lies in the direction of (dx, dz), in blocks from the cairn. A plain circle
/// read as a stamp, so the edge wanders: three slow waves in the angle, with phases drawn from the seed so
/// each world's village differs, and a per-column jitter so the marble ring is not one smooth curve.
/// Only a function of the offset and the seed, so every chunk agrees.
fn disc_edge(dx: i32, dz: i32, seed: u64) -> f32 {
    let a = (dz as f32).atan2(dx as f32);
    // Phase keys sit at x = i32::MAX, far outside any village block, so they never share a column's jitter.
    let phase = |k: i32| rand(seed ^ salt::VILLAGE_STONE_EDGE, i32::MAX, k) * std::f32::consts::TAU;
    let wave = 0.55 * (3.0 * a + phase(1)).sin()
        + 0.35 * (5.0 * a + phase(2)).sin()
        + 0.2 * (9.0 * a + phase(3)).sin();
    let jitter = rand(seed ^ salt::VILLAGE_STONE_EDGE, dx, dz) - 0.5;
    DISC + 0.9 * wave + 0.5 * jitter
}

/// Ground level outside the buildings: the stone disc with its marble ring, stone and dirt paths,
/// and trodden grass beside the dirt paths.
fn ground(dx: i32, dy: i32, dz: i32, seed: u64) -> Option<B> {
    if dy != 0 {
        return None;
    }
    let r = ((dx * dx + dz * dz) as f32).sqrt();
    let edge = disc_edge(dx, dz, seed);
    if r < edge {
        return Some(if r > edge - 1.4 { B::Marble } else { B::Cobble });
    }
    if let Some((d, stone)) = nearest_path(dx, dz, seed) {
        if d < 1.1 {
            return Some(if stone { B::Cobble } else { B::Path });
        }
        if !stone && d < 2.6 && rand(seed ^ salt::VILLAGE_STONE_EDGE, dx, dz) < 0.8 {
            return Some(B::WornGrass);
        }
    }
    None
}

/// Distance from a point to the nearest house path, and whether that path is stone. Each path runs
/// from the disc's edge to the front of a door, wandering a few blocks either side of a straight line.
fn nearest_path(dx: i32, dz: i32, seed: u64) -> Option<(f32, bool)> {
    let (x, z) = (dx as f32, dz as f32);
    let wob =
        |a: f32, b: f32| (fbm(seed ^ salt::VILLAGE_WOBBLE, a * 0.05, b * 0.05, 2) - 0.5) * 6.0;
    let (px, pz) = (x + wob(x, z), z + wob(z, x));
    let mut best: Option<(f32, bool)> = None;
    for h in HOUSES.iter() {
        let (fx, fz) = h.front();
        let (fx, fz) = (fx as f32, fz as f32);
        let len = (fx * fx + fz * fz).sqrt().max(1.0);
        let (ax, az) = (fx / len * DISC_EDGE, fz / len * DISC_EDGE);
        let d = segment_distance(px, pz, ax, az, fx, fz);
        if best.is_none_or(|b| d < b.0) {
            best = Some((d, h.stone_path));
        }
    }
    best
}

/// Distance from (px, pz) to the segment from (ax, az) to (bx, bz).
fn segment_distance(px: f32, pz: f32, ax: f32, az: f32, bx: f32, bz: f32) -> f32 {
    let (dx, dz) = (bx - ax, bz - az);
    let t = (((px - ax) * dx + (pz - az) * dz) / (dx * dx + dz * dz)).clamp(0.0, 1.0);
    let (cx, cz) = (ax + dx * t - px, az + dz * t - pz);
    (cx * cx + cz * cz).sqrt()
}
