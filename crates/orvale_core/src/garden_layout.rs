//! The Garden's fixed map (Farming Hold; plan of 17 Dec, redesign of 18 Dec after Nate's references).
//!
//! One hand-built island, identical on every install: no seed. This file is a PURE generator. It answers "what is at
//! (x, y, z)" from constants and a fixed hash, so it is deterministic and independent of load order. It uses only
//! `+ - * /`, `floor` and `sqrt` on floats (all exactly rounded), so the map is the same on Windows and Mac. It does not
//! touch the world, the registry or the worker; the dimension code calls `column` or `cell` and maps the answer to
//! block ids (`Cell::name`). The world border is `BORDER_HALF`.
//!
//! One large island about 410 blocks across, terraced, open to the south:
//!   * The ENTRY is on the south edge: a stone pad with the return portal at its rim (`RETURN_PORTAL`) and the spawn
//!     just in front of it (`SPAWN`), facing north (`FACING`) with the whole island ahead.
//!   * The centre is a low bowl (y 64) that rises in steps of 1 to 2 blocks toward the rim: terraced fields, which step
//!     up to a rock rim with outcrops and spires on the north side.
//!   * Plots of 8x8 on a 10-block grid with a 1-block grass path between them; stone avenues run along both axes. Each
//!     plot is flat at its own height, and a path cell takes the lower of the plots it touches.
//!   * A plot's tier is its distance from the centre: Hearth Rows (ready, irrigated, ripe crops), Orchard Terrace,
//!     Wildmeadow (raw dirt with wild props, the clear-your-own-field zone) and Rare Beds near the rim.
//!
//! Blocks that do not exist yet are `Hook`s: a named slot with a fallback block that exists today. When the block lands
//! in the registry, `Cell::name` returns it with no change here.
use crate::crops::{self, Crop};

/// Half the width of the square world border, in blocks. The island (radius about 205) fits with room to spare.
pub const BORDER_HALF: i32 = 256;
/// The y of the flat bowl at the centre. Plots and paths rise above it toward the rim.
pub const GROUND_Y: i32 = 64;
/// The (x, z) of the middle of the entry pad on the south edge.
pub const ENTRY: [i32; 2] = [0, 192];
/// The y of the entry pad's top layer (the floor).
pub const ENTRY_Y: i32 = 67;
/// The arrival and the return portal are one place: the rim of the entry pad on the south edge. The dimension code
/// conjures the portal here (an effect, not a block) and steps arrivals out in front of it, facing the island. Nothing
/// is built within `PORTAL_CLEAR` blocks of it, nor along the `ARRIVAL_LINE` blocks inward from it.
pub const SPAWN: [i32; 3] = [0, ENTRY_Y + 1, 198];
/// Same spot as `SPAWN`, named for the portal.
pub const RETURN_PORTAL: [i32; 3] = SPAWN;
/// Radius kept open around `SPAWN`.
pub const PORTAL_CLEAR: i32 = 3;
/// Length of the clear line running inward (north) from `SPAWN`.
pub const ARRIVAL_LINE: i32 = 12;
/// The (x, z) direction the player faces on arrival: north, toward the island.
pub const FACING: [i32; 2] = [0, -1];
/// The highest y the layout uses (the tallest spire), for callers that scan a column.
pub const TOP_Y: i32 = 150;
/// Below this y the player has fallen into the void; the game puts them back at `SPAWN`.
pub const VOID_RESCUE_Y: i32 = 24;
/// The fixed seed the Garden uses for its generator cache and chunk plan (same on every install).
pub const FIXED_SEED: u64 = 0x6172_6465_6E00_0001;

const R_ISLAND: f64 = 205.0;
const PAD_R: i32 = 11;

/// A slot for a block that is not built yet, with the block used until it is.
#[derive(Debug, PartialEq, Eq)]
pub struct Hook {
    /// The block name the finished block will have.
    pub want: &'static str,
    /// An existing block shown meanwhile.
    pub fallback: &'static str,
}

macro_rules! hooks {
    ($($id:ident = $want:literal, $fb:literal;)*) => {
        $(pub const $id: Hook = Hook { want: $want, fallback: $fb };)*
        /// Every hook, for the missing-blocks work and the test that checks the fallbacks exist.
        pub const ALL_HOOKS: &[&Hook] = &[$(&$id),*];
    };
}
hooks! {
    GARDEN_TURF = "garden_turf", "grass";
    GARDEN_SOIL = "garden_soil", "dirt";
    TERRACE_STONE = "terrace_stone", "stone_brick";
    PLANK_BRIDGE = "plank_bridge", "plank";
    IRRIGATION_CHANNEL = "irrigation_channel", "water";
    NOTICE_BOARD = "notice_board", "plank";
    HEDGE = "hedge", "leaf";
    SCARECROW = "scarecrow", "plank_fence";
    SEED_BIN = "seed_bin", "plank";
    BERRY_BUSH = "berry_bush", "bush";
    ORCHARD_TREE = "orchard_tree", "cherry_bush";
    GILDED_MAIZE = "gilded_maize_ripe", "wheat_crop";
    FROSTBLOOM = "frostbloom_ripe", "barley_crop";
    WILD_STUMP = "cut_stump", "trunk";
    WILD_BOULDER = "mossy_boulder", "cobble";
    WILD_BRAMBLE = "bramble_patch", "bush";
    WILD_WEEDS = "tall_weeds", "tall_grass";
}

/// What stands in one cell.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cell {
    Air,
    /// An existing block by name.
    Block(&'static str),
    /// A crop block at a growth stage (`crops::RIPE` is ripe).
    Crop(Crop, u8),
    Hook(&'static Hook),
}

impl Cell {
    /// The block name to place, or `None` for air. `has` says whether a block name exists in the registry, so a hook
    /// resolves to its real block as soon as it is added and to its fallback until then.
    pub fn name(&self, has: &dyn Fn(&str) -> bool) -> Option<&'static str> {
        match *self {
            Cell::Air => None,
            Cell::Block(n) => Some(n),
            Cell::Crop(c, s) => crops::block_of(c, s),
            Cell::Hook(h) => Some(if has(h.want) { h.want } else { h.fallback }),
        }
    }
}

/// Which part of the map a column belongs to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Zone {
    Void,
    /// The entry pad on the south edge.
    Plaza,
    Avenue,
    /// The 1-block path between plots.
    Path,
    HearthRows,
    OrchardTerrace,
    /// Raw dirt and wild props: clear it, till it, plant it.
    Wildmeadow,
    RareBeds,
    /// The rock rim, outcrops and spires.
    Rock,
    /// A pond with a sand bank.
    Pond,
    /// Resting fields: sunflower beds and harvested stubble with hay.
    Fallow,
    /// The wild coast: grass and vegetation with old oaks, never farmland.
    Wilds,
    /// The grassy, rocky slope between the fields and the mountain cliffs.
    Foothill,
    /// The flattened ground of a building (windmill or barn).
    Building,
    /// The ground under the raised aqueduct (the aqueduct itself is `canal_cell`).
    Canal,
}

/// What a plot is planted with.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Plot {
    Ready(Crop),
    Orchard,
    Wild,
    Rare,
    Sunflower,
    Stubble,
    Meadow,
}

/// One column: the ground, what sits on it, and how deep it goes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Column {
    pub zone: Zone,
    /// The y of the top ground layer in this column.
    pub top: i32,
    /// The block at `top`.
    pub surface: Cell,
    /// The block at `top + 1` (a crop, a bush, a prop), or air.
    pub above: Cell,
    /// The lowest solid y. Below it is the void.
    pub bottom: i32,
    /// The y of the water surface above `top`, for a pond: every cell from `top + 1` up to it is water.
    pub water: Option<i32>,
}

fn hash(x: i32, z: i32, salt: u64) -> u64 {
    let mut h = FIXED_SEED ^ salt.wrapping_mul(0x9E37_79B9_7F4A_7C15);
    h ^= (x as u32 as u64) << 32 | (z as u32 as u64);
    h = (h ^ (h >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    h = (h ^ (h >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    h ^ (h >> 31)
}

fn d2(x: i32, z: i32) -> i32 {
    x * x + z * z
}

fn dist(x: i32, z: i32) -> f64 {
    (d2(x, z) as f64).sqrt()
}

fn lattice(ix: i32, iz: i32, salt: u64) -> f64 {
    (hash(ix, iz, salt) >> 11) as f64 / (1u64 << 53) as f64
}

fn smooth(t: f64) -> f64 {
    t * t * (3.0 - 2.0 * t)
}

/// Smooth value noise in 0..1.
fn vnoise(x: f64, z: f64, salt: u64) -> f64 {
    let (fx, fz) = (x.floor(), z.floor());
    let (ix, iz) = (fx as i32, fz as i32);
    let (tx, tz) = (smooth(x - fx), smooth(z - fz));
    let a = lattice(ix, iz, salt);
    let b = lattice(ix + 1, iz, salt);
    let c = lattice(ix, iz + 1, salt);
    let d = lattice(ix + 1, iz + 1, salt);
    let top = a + (b - a) * tx;
    let bot = c + (d - c) * tx;
    top + (bot - top) * tz
}

/// 0 below `a`, 1 above `b`, smooth between.
fn sstep(a: f64, b: f64, x: f64) -> f64 {
    smooth(((x - a) / (b - a)).clamp(0.0, 1.0))
}

/// How far north a point is: 0 at the south edge, 1 at the north edge.
fn north(z: i32) -> f64 {
    (0.5 - 0.5 * z as f64 / R_ISLAND as f64).clamp(0.0, 1.0)
}

/// The island's effective radius at a point: its distance from the centre plus a slow wobble that makes the coast
/// irregular. The wobble fades out near the entry so the pad always has ground behind it.
fn edge_r(x: i32, z: i32) -> f64 {
    let fade = (dist(x - ENTRY[0], z - ENTRY[1]) / 40.0).clamp(0.0, 1.0);
    dist(x, z) + 36.0 * (vnoise(x as f64 / 70.0, z as f64 / 70.0, 5) - 0.5) * fade
}

/// The continuous height of the ground in blocks above `GROUND_Y`, before terracing: a bowl that rises toward the
/// rim (more on the north side) with hills and hollows laid over it. Flat at the entry.
fn raw_h(x: i32, z: i32) -> f64 {
    let (fx, fz) = (x as f64, z as f64);
    let d = dist(x, z) / R_ISLAND;
    let bowl = (3.0 + 11.0 * north(z)) * sstep(0.25, 0.78, d);
    let n = 0.6 * vnoise(fx / 38.0, fz / 38.0, 6)
        + 0.25 * vnoise(fx / 17.0, fz / 17.0, 11)
        + 0.15 * vnoise(fx / 8.0, fz / 8.0, 12);
    let ridge = 3.0 * (1.0 - (2.0 * vnoise(fx / 55.0, fz / 55.0, 13) - 1.0).abs());
    let knoll = 4.0 * sstep(0.74, 0.9, vnoise(fx / 25.0, fz / 25.0, 14));
    let hills = (6.0 * (n - 0.5) + ridge + knoll - 1.5) * sstep(0.08, 0.35, d);
    let (score, thr) = rock_score(x, z);
    let foot = 6.0 * sstep(thr - 0.22, thr, score) * sstep(1.02, 0.94, thr);
    let w = sstep(18.0, 48.0, dist(x - ENTRY[0], z - ENTRY[1]));
    let entry_raw = (ENTRY_Y - GROUND_Y) as f64;
    entry_raw + (bowl + hills + foot - entry_raw) * w
}

/// The y of the top ground layer: the height field cut into terraces. Each terrace is flat and the risers between
/// them are one block, so the steps follow the contours of the land instead of a grid.
fn ground_natural(x: i32, z: i32) -> i32 {
    if dist(x - ENTRY[0], z - ENTRY[1]) <= PAD_R as f64 + 1.5 {
        return ENTRY_Y;
    }
    let r = raw_h(x, z);
    let f = r.floor();
    GROUND_Y + (f + sstep(0.3, 0.7, r - f) + 0.5).floor() as i32
}

/// The y of the top ground layer, with each building's site levelled and blended into the land around it.
fn ground_h(x: i32, z: i32) -> i32 {
    let natural = ground_natural(x, z);
    for b in BUILDINGS {
        let d = dist(x - b.x, z - b.z);
        if d < b.r + 5.0 {
            let y0 = ground_natural(b.x, b.z);
            if d <= b.r {
                return y0;
            }
            let w = 1.0 - (d - b.r) / 5.0;
            return natural + ((y0 - natural) as f64 * w).round() as i32;
        }
    }
    natural
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Kind {
    Windmill,
    Barn,
    Silo,
    Shed,
}

struct Building {
    kind: Kind,
    x: i32,
    z: i32,
    /// Radius of the levelled site.
    r: f64,
}

/// Hand-placed buildings, all facing south (toward the entry). Sites are on open ground away from ponds and the
/// aqueduct.
const fn site(kind: Kind, x: i32, z: i32, r: f64) -> Building {
    Building { kind, x, z, r }
}

#[rustfmt::skip]
const BUILDINGS: &[Building] = &[
    site(Kind::Windmill, 34, -34, 7.0),
    site(Kind::Barn, -42, -22, 9.0),
    site(Kind::Windmill, 96, 72, 7.0),
    site(Kind::Barn, -86, 92, 9.0),
    site(Kind::Windmill, -30, 150, 7.0),
    site(Kind::Silo, -58, -40, 6.0),
    site(Kind::Silo, 70, 58, 6.0),
    site(Kind::Shed, 62, -6, 6.0),
    site(Kind::Shed, 20, 96, 6.0),
    site(Kind::Windmill, -128, -6, 7.0),
];

/// The floor block of a building site: stone inside a mill, planks inside a barn, packed path around.
fn building_ground(x: i32, z: i32) -> Option<Cell> {
    for b in BUILDINGS {
        let (dx, dz) = (x - b.x, z - b.z);
        if dist(dx, dz) <= b.r {
            let inside = match b.kind {
                Kind::Windmill => dx.abs() <= 4 && dz.abs() <= 4,
                Kind::Barn => dx.abs() <= 5 && dz.abs() <= 3,
                Kind::Silo => dx.abs() <= 3 && dz.abs() <= 3,
                Kind::Shed => dx.abs() <= 3 && dz.abs() <= 2,
            };
            return Some(match (inside, b.kind) {
                (true, Kind::Windmill) => Cell::Block("stone_brick"),
                (true, Kind::Barn | Kind::Shed) => Cell::Block("plank"),
                (true, Kind::Silo) => Cell::Block("stone_brick"),
                _ => Cell::Block("path"),
            });
        }
    }
    None
}

/// The blocks of the buildings above their floor (`dy` >= 1): a tapered windmill with a thatched cap and four sails,
/// and a barn with a gabled roof, a wide south door and hay inside.
fn building_cell(x: i32, y: i32, z: i32) -> Option<Cell> {
    for b in BUILDINGS {
        let (dx, dz) = (x - b.x, z - b.z);
        if dx.abs() > 14 || dz.abs() > 14 {
            continue;
        }
        let dy = y - ground_natural(b.x, b.z);
        if dy < 1 {
            return None;
        }
        return match b.kind {
            Kind::Windmill => windmill_cell(dx, dy, dz),
            Kind::Barn => barn_cell(dx, dy, dz),
            Kind::Silo => silo_cell(dx, dy, dz),
            Kind::Shed => shed_cell(dx, dy, dz),
        };
    }
    None
}

fn windmill_cell(dx: i32, dy: i32, dz: i32) -> Option<Cell> {
    // The tower narrows from half-width 4 to 2 as it rises. Floors every 5 blocks, a door on the south side.
    let w = if dy <= 5 {
        4
    } else if dy <= 10 {
        3
    } else {
        2
    };
    let tower_top = 14;
    if dy <= tower_top && dx.abs() <= w && dz.abs() <= w {
        let wall = dx.abs() == w || dz.abs() == w;
        let corner = dx.abs() == w && dz.abs() == w;
        if wall {
            if dz == w && dx.abs() <= 1 && dy <= 3 {
                return Some(Cell::Air); // door
            }
            if dz == w && dx == 0 && dy == 9 {
                return Some(Cell::Air); // window
            }
            return Some(if dy <= 3 {
                Cell::Block("stone_brick")
            } else if corner {
                Cell::Block("trunk")
            } else {
                Cell::Block("plank")
            });
        }
        if dy % 5 == 0 {
            return Some(Cell::Block("plank")); // floors
        }
        return Some(Cell::Air);
    }
    // Thatched cap: a stepped cone over the tower.
    if (tower_top + 1..=tower_top + 4).contains(&dy) {
        let rr = 3 - (dy - tower_top - 1).min(3) / 1;
        if dx.abs() <= rr.max(0) && dz.abs() <= rr.max(0) && rr >= 0 {
            return Some(Cell::Block("thatch"));
        }
    }
    // Sails: a hub on the south face and four arms of 8 blocks with white cloth, turning round a beam.
    let hub_y = 12;
    let face = 3; // z of the hub plane relative to the tower centre (the tower is 2 wide at the top, w=2)
    if dz == face + 1 || dz == face {
        let (ax, ay) = (dx, dy - hub_y);
        if dz == face + 1 {
            if ax == 0 && ay == 0 {
                return Some(Cell::Block("trunk"));
            }
            let arm = (ay == 0 && ax.abs() <= 8) || (ax == 0 && ay.abs() <= 8);
            if arm {
                return Some(Cell::Block("plank_fence"));
            }
            let sail = ((ax.abs() >= 3 && ax.abs() <= 8) && ay == 1 && ax > 0)
                || ((ax.abs() >= 3 && ax.abs() <= 8) && ay == -1 && ax < 0)
                || ((ay.abs() >= 3 && ay.abs() <= 8) && ax == 1 && ay < 0)
                || ((ay.abs() >= 3 && ay.abs() <= 8) && ax == -1 && ay > 0);
            if sail {
                return Some(Cell::Block("birch"));
            }
        } else if ax == 0 && ay == 0 {
            return Some(Cell::Block("trunk")); // the axle through the face
        }
    }
    None
}

/// A round grain silo: a stone-footed tower of planks with trunk bands, 16 high, a south door and a thatched dome.
fn silo_cell(dx: i32, dy: i32, dz: i32) -> Option<Cell> {
    let d = dx * dx + dz * dz;
    if dy <= 16 && d <= 10 {
        if d >= 6 {
            if dx == 0 && dz == 3 && dy <= 2 {
                return Some(Cell::Air);
            }
            return Some(Cell::Block(if dy <= 4 {
                "stone_brick"
            } else if dy % 4 == 0 {
                "trunk"
            } else {
                "plank"
            }));
        }
        return Some(Cell::Air);
    }
    let cap = dy - 16;
    if (1..=4).contains(&cap) {
        let r2 = [10, 8, 5, 2][(cap - 1) as usize];
        if d <= r2 {
            return Some(Cell::Block("thatch"));
        }
    }
    None
}

/// A small open-fronted shed 7 by 5 with a thatched roof, hay and a post.
fn shed_cell(dx: i32, dy: i32, dz: i32) -> Option<Cell> {
    if dx.abs() > 4 || dz.abs() > 3 {
        return None;
    }
    if dy == 4 {
        return Some(Cell::Block("thatch"));
    }
    if dx.abs() > 3 || dz.abs() > 2 || dy > 3 {
        return None;
    }
    if dz == 2 {
        // Open south front: two posts only.
        return Some(if dx.abs() == 3 {
            Cell::Block("trunk")
        } else {
            Cell::Air
        });
    }
    if dx.abs() == 3 || dz == -2 {
        return Some(Cell::Block("plank"));
    }
    if dy == 1 && dz == -1 && dx.abs() <= 1 {
        return Some(Cell::Block("hay_bale"));
    }
    Some(Cell::Air)
}

fn barn_cell(dx: i32, dy: i32, dz: i32) -> Option<Cell> {
    // 11 by 7, walls 4 high, gabled roof along x with a ridge at dy 8.
    if dx.abs() > 6 || dz.abs() > 4 {
        return None;
    }
    let roof_dy = 5 + (4 - dz.abs());
    if dx.abs() <= 6 && dy == roof_dy {
        return Some(Cell::Block("thatch"));
    }
    if dx.abs() > 5 || dz.abs() > 3 {
        return None;
    }
    let wall = dx.abs() == 5 || dz.abs() == 3;
    if dy <= 4 || dy < roof_dy {
        if wall {
            // Wide south door, small hay hatch in the north gable, trunk corners.
            if dz == 3 && dx.abs() <= 2 && dy <= 3 {
                return Some(Cell::Air);
            }
            if dx.abs() == 5 && dz.abs() == 3 {
                return Some(Cell::Block("trunk"));
            }
            if dy == 1 {
                return Some(Cell::Block("stone_brick"));
            }
            return Some(Cell::Block("plank"));
        }
        // Hay along the north wall, empty floor elsewhere.
        if dy == 1 && dz == -2 && dx.abs() <= 3 {
            return Some(Cell::Block("hay_bale"));
        }
        return Some(Cell::Air);
    }
    None
}

const FIELD: f64 = 38.0;

/// The field (a warped Voronoi cell about 38 blocks across) a point is in: its id, the distance to its seed point and
/// the distances to the nearest two seeds, which give the distance to the field's edge.
struct FieldAt {
    /// Width of the field's cell: 24, 38 or 54.
    scale: f64,
    id: (i32, i32),
    seed: (f64, f64),
    edge: f64,
}

fn field_at(x: i32, z: i32) -> FieldAt {
    let (fx, fz) = (x as f64, z as f64);
    let wx = fx + 32.0 * (vnoise(fx / 48.0, fz / 48.0, 20) - 0.5);
    let wz = fz + 32.0 * (vnoise(fx / 48.0, fz / 48.0, 21) - 0.5);
    // Three field sizes in broad patches of land: small plots, ordinary fields and big open fields. Where the patches
    // meet there is a hedgerow path.
    let m = vnoise(fx / 110.0, fz / 110.0, 40);
    let (field, tag) = if m > 0.58 {
        (24.0, 1)
    } else if m < 0.36 {
        (54.0, 2)
    } else {
        (FIELD, 0)
    };
    let seam = (m - 0.58).abs().min((m - 0.36).abs()) < 0.012;
    let (ci, cj) = ((wx / field).floor() as i32, (wz / field).floor() as i32);
    let (mut f1, mut f2) = (f64::MAX, f64::MAX);
    let (mut id, mut seed) = ((0, 0), (0.0, 0.0));
    for di in -1..=1 {
        for dj in -1..=1 {
            let (i, j) = (ci + di, cj + dj);
            let sx = (i as f64 + 0.15 + 0.7 * lattice(i, j, 23 + tag * 100)) * field;
            let sz = (j as f64 + 0.15 + 0.7 * lattice(i, j, 24 + tag * 100)) * field;
            let d = ((wx - sx) * (wx - sx) + (wz - sz) * (wz - sz)).sqrt();
            if d < f1 {
                f2 = f1;
                f1 = d;
                id = (i + tag as i32 * 1000, j);
                seed = (sx, sz);
            } else if d < f2 {
                f2 = d;
            }
        }
    }
    FieldAt {
        scale: field,
        id,
        seed,
        edge: if seam { 0.0 } else { (f2 - f1) * 0.5 },
    }
}

/// What a field is planted with, from its distance to the centre of the island (with some noise, so the tiers have
/// ragged borders).
fn field_kind(id: (i32, i32), seed: (f64, f64)) -> Plot {
    let r = (seed.0 * seed.0 + seed.1 * seed.1).sqrt() + 30.0 * (lattice(id.0, id.1, 25) - 0.5);
    let v = hash(id.0, id.1, 29) % 100;
    let crop = Crop::ALL[(hash(id.0, id.1, 26) % Crop::ALL.len() as u64) as usize];
    if r <= 58.0 {
        match v {
            0..=63 => Plot::Ready(crop),
            64..=79 => Plot::Sunflower,
            _ => Plot::Stubble,
        }
    } else if r <= 98.0 {
        match v {
            0..=51 => Plot::Orchard,
            52..=75 => Plot::Meadow,
            76..=89 => Plot::Ready(crop),
            _ => Plot::Sunflower,
        }
    } else if r <= 138.0 {
        if v < 70 {
            Plot::Wild
        } else {
            Plot::Meadow
        }
    } else if v < 82 {
        Plot::Rare
    } else {
        Plot::Ready(crop)
    }
}

fn plot_zone(p: Plot) -> Zone {
    match p {
        Plot::Ready(_) => Zone::HearthRows,
        Plot::Orchard | Plot::Meadow => Zone::OrchardTerrace,
        Plot::Sunflower | Plot::Stubble => Zone::Fallow,
        Plot::Wild => Zone::Wildmeadow,
        Plot::Rare => Zone::RareBeds,
    }
}

/// The ground block and the thing above it inside a field. Crop fields have a water channel every 9th row, so every
/// row is within the hydration radius, and the rows run along x or z depending on the field.
fn field_cells(p: Plot, f: &FieldAt, x: i32, z: i32) -> (Cell, Cell) {
    let h = hash(x, z, 2);
    let along_x = hash(f.id.0, f.id.1, 27) & 1 == 0;
    let shift = (hash(f.id.0, f.id.1, 28) % 9) as i32;
    let u = if along_x { z } else { x };
    let channel = (u + shift).rem_euclid(9) == 4;
    match p {
        Plot::Ready(_) | Plot::Rare if channel => (Cell::Hook(&IRRIGATION_CHANNEL), Cell::Air),
        Plot::Ready(c) => {
            let above = if h % 29 == 0 {
                Cell::Hook(&SCARECROW)
            } else {
                Cell::Crop(c, crops::RIPE)
            };
            (Cell::Block("wet_tilled_dirt"), above)
        }
        Plot::Rare => {
            let crop = if (x + z) % 2 == 0 {
                &GILDED_MAIZE
            } else {
                &FROSTBLOOM
            };
            (Cell::Block("wet_tilled_dirt"), Cell::Hook(crop))
        }
        Plot::Orchard => {
            let above = match h % 90 {
                0..=1 => Cell::Hook(&ORCHARD_TREE),
                2..=7 => Cell::Hook(&BERRY_BUSH),
                8..=15 => Cell::Block("sunflower"),
                _ => Cell::Air,
            };
            (Cell::Hook(&GARDEN_TURF), above)
        }
        Plot::Sunflower => {
            let above = if h % 23 == 0 {
                Cell::Hook(&SCARECROW)
            } else if (x + z) % 2 == 0 && h % 5 != 0 {
                Cell::Block("sunflower")
            } else {
                Cell::Air
            };
            (Cell::Hook(&GARDEN_SOIL), above)
        }
        Plot::Stubble => {
            let above = match h % 41 {
                0 => Cell::Hook(&SCARECROW),
                1..=3 => Cell::Block("hay_bale"),
                _ => Cell::Air,
            };
            (Cell::Block("tilled_dirt"), above)
        }
        Plot::Meadow => {
            let above = match h % 100 {
                0..=7 => Cell::Block("sunflower"),
                8..=14 => Cell::Block("bush"),
                15..=44 => Cell::Block("tall_grass"),
                45..=52 => Cell::Hook(&WILD_WEEDS),
                _ => Cell::Air,
            };
            (Cell::Hook(&GARDEN_TURF), above)
        }
        Plot::Wild => {
            let above = match h % 100 {
                0..=2 => Cell::Hook(&WILD_STUMP),
                3..=5 => Cell::Hook(&WILD_BOULDER),
                6..=7 => Cell::Hook(&WILD_BRAMBLE),
                8..=9 => Cell::Block("sunflower"),
                10..=15 => Cell::Block("bush"),
                16..=45 => Cell::Hook(&WILD_WEEDS),
                _ => Cell::Air,
            };
            (Cell::Block("dirt"), above)
        }
    }
}

/// The x of the winding main avenue at a given z: it leaves the entry straight, then meanders north.
fn avenue_x(z: i32) -> f64 {
    let run = (ENTRY[1] - z) as f64;
    36.0 * (vnoise(z as f64 / 70.0, 0.5, 22) - 0.5) * sstep(10.0, 60.0, run)
}

/// How far into the mountains a point is: (score, threshold). Rock starts where score >= threshold; the foothills
/// are the 0.2 below it. The threshold is high (no mountain) on the south side.
fn rock_score(x: i32, z: i32) -> (f64, f64) {
    let d = dist(x, z) / R_ISLAND;
    let b = north(z);
    let score = d + 0.10 * (vnoise(x as f64 / 30.0, z as f64 / 30.0, 7) - 0.5);
    let thr = 0.80 + 0.45 * (1.0 - b) * (1.0 - b);
    // No mountains where the threshold is high: the south and the flanks stay open coast.
    (score, if thr > 1.02 { 9.0 } else { thr })
}

/// The top of a rock outcrop at a cell, if the cell is rock: cliffs in ledges 3 blocks high rising from the foothills,
/// with a few tall spires.
fn rock_top(x: i32, z: i32) -> Option<i32> {
    let (score, thr) = rock_score(x, z);
    if score < thr {
        return None;
    }
    let t = sstep(thr, thr + 0.17, score);
    let cliff = t * 34.0 * (0.35 + 0.65 * vnoise(x as f64 / 14.0, z as f64 / 14.0, 8));
    let n = vnoise(x as f64 / 40.0, z as f64 / 40.0, 9);
    let spire = 20.0 * sstep(0.72, 0.85, n) * t;
    let ledges = ((cliff + spire) / 3.0).floor() * 3.0;
    Some((ground_natural(x, z) + 2 + ledges as i32).min(TOP_Y - 1))
}

fn bottom_for(top: i32, inside_by: f64) -> i32 {
    top - 6 - (inside_by / 3.0).clamp(0.0, 30.0) as i32
}

/// The column at (`x`, `z`), or `None` for open void.
pub fn column(x: i32, z: i32) -> Option<Column> {
    let er = edge_r(x, z);
    if er > R_ISLAND {
        return None;
    }
    let inside = R_ISLAND - er;
    if let Some(top) = rock_top(x, z) {
        let h = hash(x, z, 10) % 100;
        let (surface, above) = if h < 22 {
            let above = match h % 5 {
                0 => Cell::Hook(&WILD_WEEDS),
                1 => Cell::Block("bush"),
                _ => Cell::Air,
            };
            (Cell::Hook(&GARDEN_TURF), above)
        } else {
            let n = if h < 70 {
                "stone"
            } else if h < 92 {
                "dark_stone"
            } else {
                "cobble"
            };
            (Cell::Block(n), Cell::Air)
        };
        return Some(Column {
            zone: Zone::Rock,
            top,
            surface,
            above,
            bottom: bottom_for(top, inside),
            water: None,
        });
    }
    let top = ground_h(x, z);
    let bottom = bottom_for(top, inside);
    let mk = |zone, surface, above| Column {
        zone,
        top,
        surface,
        above,
        bottom,
        water: None,
    };
    if let Some(p) = pond_column(x, z, inside) {
        return Some(p);
    }
    if canal_dist(x, z).0 <= 2.6 && canal_dist(x, z).1 < canal_end() {
        return Some(mk(Zone::Canal, Cell::Hook(&GARDEN_TURF), Cell::Air));
    }
    if let Some(surface) = building_ground(x, z) {
        return Some(mk(Zone::Building, surface, Cell::Air));
    }
    let (ex, ez) = (x - ENTRY[0], z - ENTRY[1]);
    if d2(ex, ez) <= PAD_R * PAD_R {
        let ring = d2(ex, ez) >= 9 * 9;
        let above = if ring && (ex + ez).rem_euclid(4) == 0 && x.abs() > 2 {
            Cell::Block("lantern")
        } else {
            Cell::Air
        };
        return Some(mk(Zone::Plaza, Cell::Hook(&TERRACE_STONE), above));
    }
    let wild_w = 24.0 + 14.0 * vnoise(x as f64 / 40.0, z as f64 / 40.0, 41);
    let hh = hash(x, z, 2) % 100;
    let (score, thr) = rock_score(x, z);
    let on_avenue = z < ENTRY[1] && z > -140 && (x as f64 - avenue_x(z)).abs() <= 1.6;
    if !on_avenue && score >= thr - 0.2 && thr < 1.15 {
        // Foothills: grass thinning to scree, with boulders and shrubs, before the cliffs begin.
        let k = sstep(thr - 0.2, thr, score);
        let stony = (hh as f64) < 12.0 + 55.0 * k;
        let surface = if stony {
            Cell::Block(if hh % 3 == 0 { "cobble" } else { "stone" })
        } else {
            Cell::Hook(&GARDEN_TURF)
        };
        let above = match hh % 20 {
            0 => Cell::Hook(&WILD_BOULDER),
            1 | 2 => Cell::Block("bush"),
            3..=6 => Cell::Hook(&WILD_WEEDS),
            _ => Cell::Air,
        };
        return Some(mk(Zone::Foothill, surface, above));
    }
    if !on_avenue && inside < wild_w {
        let above = match hh {
            0..=24 => Cell::Hook(&WILD_WEEDS),
            25..=30 => Cell::Block("bush"),
            31..=35 => Cell::Block("sunflower"),
            36..=37 => Cell::Hook(&WILD_BOULDER),
            38 => Cell::Hook(&WILD_BRAMBLE),
            39..=65 => Cell::Block("tall_grass"),
            _ => Cell::Air,
        };
        return Some(mk(Zone::Wilds, Cell::Hook(&GARDEN_TURF), above));
    }
    if on_avenue {
        return Some(mk(Zone::Avenue, Cell::Block("stone_brick"), Cell::Air));
    }
    let f = field_at(x, z);
    let h = hash(x, z, 2);
    // Paths and verges are narrower between small plots.
    let sw = (f.scale / 38.0).clamp(0.6, 1.4);
    let (path_w, verge_w, fence_w) = (
        (1.7 * sw).max(1.1),
        (3.6 * sw).max(2.3),
        (2.7 * sw).max(1.7),
    );
    if f.edge < path_w {
        return Some(mk(Zone::Path, Cell::Block("path"), Cell::Air));
    }
    if f.edge < verge_w {
        let kind = field_kind(f.id, f.seed);
        let roll = hash(f.id.0, f.id.1, 30) % 100;
        let farmed = !matches!(kind, Plot::Wild | Plot::Meadow);
        if f.edge >= fence_w && h % 11 != 0 {
            if roll < 30 && farmed {
                return Some(mk(
                    Zone::Path,
                    Cell::Hook(&GARDEN_TURF),
                    Cell::Block("plank_fence"),
                ));
            }
            if (30..52).contains(&roll) && !matches!(kind, Plot::Wild) {
                return Some(mk(Zone::Path, Cell::Hook(&GARDEN_TURF), Cell::Hook(&HEDGE)));
            }
        }
        let above = match h % 14 {
            0 => Cell::Block("sunflower"),
            1 | 2 => Cell::Hook(&WILD_WEEDS),
            _ => Cell::Air,
        };
        return Some(mk(Zone::Path, Cell::Hook(&GARDEN_TURF), above));
    }
    let p = field_kind(f.id, f.seed);
    let (surface, above) = field_cells(p, &f, x, z);
    Some(mk(plot_zone(p), surface, above))
}

/// Ponds: (x, z, radius). Each is a round basin with a sand bank, flat water, on level ground away from the avenues.
const PONDS: [(i32, i32, i32); 4] = [(-72, 52, 9), (88, -48, 11), (40, 118, 8), (-100, -80, 10)];

fn pond_column(x: i32, z: i32, inside: f64) -> Option<Column> {
    for (cx, cz, r) in PONDS {
        let dp = dist(x - cx, z - cz);
        if dp > r as f64 + 2.0 {
            continue;
        }
        let level = ground_h(cx, cz);
        let natural = ground_h(x, z);
        let (top, water, zone, surface) = if dp <= r as f64 {
            (level - 3, Some(level - 1), Zone::Pond, Cell::Block("sand"))
        } else if dp <= r as f64 + 1.0 {
            (natural.max(level), None, Zone::Pond, Cell::Block("sand"))
        } else {
            (
                natural.max(level),
                None,
                Zone::Pond,
                Cell::Hook(&GARDEN_TURF),
            )
        };
        return Some(Column {
            zone,
            top,
            surface,
            above: Cell::Air,
            bottom: bottom_for(top, inside),
            water,
        });
    }
    None
}

/// The y of the aqueduct's water. The channel is flat; it stands on piers over low ground and is cut through the rock.
pub const AQUEDUCT_Y: i32 = 84;
/// The lowest y of the waterfall where the aqueduct leaves the island.
const FALL_BOTTOM: i32 = 36;
/// The aqueduct's centre line, from a spring in the north rim, round the west side to the south-west coast. The last
/// point is far outside the island; the water ends where the line leaves the island (`canal_end`).
const CANAL: [(f64, f64); 6] = [
    (-35.0, -168.0),
    (-105.0, -118.0),
    (-150.0, -30.0),
    (-135.0, 60.0),
    (-105.0, 128.0),
    (-84.0, 230.0),
];

/// Distance of a point from the aqueduct's centre line, and the arc length along it of the nearest point.
fn canal_dist(x: i32, z: i32) -> (f64, f64) {
    let (px, pz) = (x as f64, z as f64);
    let (mut best, mut at, mut run) = (f64::MAX, 0.0, 0.0);
    for w in CANAL.windows(2) {
        let (ax, az, bx, bz) = (w[0].0, w[0].1, w[1].0, w[1].1);
        let (dx, dz) = (bx - ax, bz - az);
        let len = (dx * dx + dz * dz).sqrt();
        let t = (((px - ax) * dx + (pz - az) * dz) / (len * len)).clamp(0.0, 1.0);
        let (qx, qz) = (ax + dx * t, az + dz * t);
        let d = ((px - qx) * (px - qx) + (pz - qz) * (pz - qz)).sqrt();
        if d < best {
            best = d;
            at = run + len * t;
        }
        run += len;
    }
    (best, at)
}

/// Arc length where the aqueduct leaves the island and its water falls into the void.
fn canal_end() -> f64 {
    static END: std::sync::OnceLock<f64> = std::sync::OnceLock::new();
    *END.get_or_init(|| {
        let last = CANAL[CANAL.len() - 1];
        let prev = CANAL[CANAL.len() - 2];
        let (dx, dz) = (last.0 - prev.0, last.1 - prev.1);
        let len = (dx * dx + dz * dz).sqrt();
        let mut before = 0.0;
        for w in CANAL.windows(2).take(CANAL.len() - 2) {
            before += ((w[1].0 - w[0].0).powi(2) + (w[1].1 - w[0].1).powi(2)).sqrt();
        }
        let mut t = 0.0;
        while t < len {
            let (x, z) = (
                (prev.0 + dx * t / len).round() as i32,
                (prev.1 + dz * t / len).round() as i32,
            );
            if edge_r(x, z) > R_ISLAND {
                return before + t;
            }
            t += 0.5;
        }
        before + len
    })
}

/// The aqueduct: a 3-wide water channel at `AQUEDUCT_Y` between stone walls, a beam under it and a pier every 8
/// blocks, with headroom cleared where it cuts through rock. At its end the water falls off the island.
fn canal_cell(x: i32, y: i32, z: i32) -> Option<Cell> {
    let (d, s) = canal_dist(x, z);
    if d > 2.6 {
        return None;
    }
    let end = canal_end();
    if s >= end - 0.5 {
        return (d <= 1.5 && (FALL_BOTTOM..=AQUEDUCT_Y).contains(&y))
            .then_some(Cell::Block("water"));
    }
    let wall = Cell::Hook(&TERRACE_STONE);
    match y - AQUEDUCT_Y {
        0 => Some(if d <= 1.4 { Cell::Block("water") } else { wall }),
        1 => Some(if d <= 1.4 { Cell::Air } else { wall }),
        2..=4 => Some(Cell::Air),
        -1 => Some(wall),
        -2 => Some(wall),
        _ => (d > 1.4 && s % 8.0 < 2.0 && column(x, z).is_some_and(|c| y >= c.bottom))
            .then_some(wall),
    }
}

/// Old-growth oaks grow along the coast, in the wild band. Anchors are on a jittered 16-block grid, found once.
const TREE_GRID: i32 = 16;

#[derive(Clone, Copy)]
struct Tree {
    x: i32,
    z: i32,
    y0: i32,
    h: i32,
    seed: u64,
}

fn trees() -> &'static std::collections::HashMap<(i32, i32), Tree> {
    static T: std::sync::OnceLock<std::collections::HashMap<(i32, i32), Tree>> =
        std::sync::OnceLock::new();
    T.get_or_init(|| {
        let mut m = std::collections::HashMap::new();
        let n = BORDER_HALF / TREE_GRID + 1;
        for gi in -n..=n {
            for gj in -n..=n {
                let h = hash(gi, gj, 50);
                if h % 100 >= 85 {
                    continue;
                }
                let x = gi * TREE_GRID + ((h >> 8) % TREE_GRID as u64) as i32;
                let z = gj * TREE_GRID + ((h >> 20) % TREE_GRID as u64) as i32;
                let inside = R_ISLAND - edge_r(x, z);
                if !(7.0..=26.0).contains(&inside) {
                    continue;
                }
                if let Some(c) = column(x, z) {
                    if c.zone == Zone::Wilds {
                        m.insert(
                            (gi, gj),
                            Tree {
                                x,
                                z,
                                y0: c.top,
                                h: 15 + ((h >> 32) % 8) as i32,
                                seed: h,
                            },
                        );
                    }
                }
            }
        }
        m
    })
}

/// A tree's block at an offset from its trunk base (`dy` >= 1): flared roots, a 3x3 trunk, four limbs that bend
/// outward, and a wide crown of leaves with gaps in it.
fn oak_cell(t: &Tree, dx: i32, dy: i32, dz: i32) -> Option<Cell> {
    let trunk = Cell::Block("trunk");
    if dy <= 3 && dx.abs() <= 2 && dz.abs() <= 2 && dx.abs() + dz.abs() <= 3 {
        return Some(trunk); // flared roots
    }
    if dy <= t.h && dx.abs() <= 1 && dz.abs() <= 1 {
        return Some(trunk);
    }
    // Limbs.
    let mut ends = [(0, 0, 0); 4];
    for (k, (ux, uz)) in [(1, 0), (-1, 0), (0, 1), (0, -1)].into_iter().enumerate() {
        let start = t.h - 6 + (k as i32 * 2 + (t.seed >> (k * 5)) as i32 % 3) % 5;
        let len = 6 + ((t.seed >> (10 + k * 3)) % 3) as i32;
        for i in 2..=len {
            let (lx, ly, lz) = (ux * i, start + i / 2, uz * i);
            if (dx, dy, dz) == (lx, ly, lz) {
                return Some(trunk);
            }
        }
        ends[k] = (ux * len, start + len / 2 + 1, uz * len);
    }
    // Crown: one big blob over the top, a smaller one at the end of each limb.
    let blob = |cx: i32, cy: i32, cz: i32, r: f64| {
        let (a, b, c) = ((dx - cx) as f64, (dy - cy) as f64 * 1.5, (dz - cz) as f64);
        a * a + b * b + c * c <= r * r
    };
    let in_crown =
        blob(0, t.h + 2, 0, 7.5) || ends.iter().any(|&(ex, ey, ez)| blob(ex, ey + 1, ez, 5.0));
    if in_crown {
        let h = hash(dx + t.x, dy * 131 + dz + t.z, 51) % 100;
        if h < 14 {
            return None; // gap
        }
        return Some(Cell::Block(if h > 88 { "light_leaf" } else { "leaf" }));
    }
    None
}

/// The (x, z) of every old oak's trunk, sorted.
pub fn tree_positions() -> Vec<[i32; 2]> {
    let mut v: Vec<[i32; 2]> = trees().values().map(|t| [t.x, t.z]).collect();
    v.sort();
    v
}

fn tree_cell(x: i32, y: i32, z: i32) -> Option<Cell> {
    let (gi, gj) = (x.div_euclid(TREE_GRID), z.div_euclid(TREE_GRID));
    for di in -1..=1 {
        for dj in -1..=1 {
            if let Some(t) = trees().get(&(gi + di, gj + dj)) {
                let (dx, dy, dz) = (x - t.x, y - t.y0, z - t.z);
                if dy >= 1 && dy <= t.h + 12 && dx.abs() <= 13 && dz.abs() <= 13 {
                    if let Some(c) = oak_cell(t, dx, dy, dz) {
                        return Some(c);
                    }
                }
            }
        }
    }
    None
}

/// The entry pad's landmark, built above the floor (`dy` = blocks above the pad): a notice board on two posts east of
/// the spawn. The portal is a conjured effect at `RETURN_PORTAL`, not a block.
fn landmark(x: i32, dy: i32, z: i32) -> Option<Cell> {
    if x == 6 && (ENTRY[1] - 1..=ENTRY[1] + 1).contains(&z) {
        return match (z - ENTRY[1], dy) {
            (-1 | 1, 1..=2) => Some(Cell::Block("plank_fence")),
            (_, 3) => Some(Cell::Hook(&NOTICE_BOARD)),
            _ => None,
        };
    }
    None
}

/// What is at (`x`, `y`, `z`). To read many cells of one column, call `column` once and use `cell_in`.
pub fn cell(x: i32, y: i32, z: i32) -> Cell {
    match column(x, z) {
        Some(c) => cell_in(&c, x, y, z),
        None => overlay(x, y, z).unwrap_or(Cell::Air),
    }
}

/// Buildings, the aqueduct and trees: the things that stand above or cut through the columns.
fn overlay(x: i32, y: i32, z: i32) -> Option<Cell> {
    canal_cell(x, y, z)
        .or_else(|| building_cell(x, y, z))
        .or_else(|| tree_cell(x, y, z))
}

/// The cell at (`x`, `y`, `z`) given that column's data `c` (from `column(x, z)`), which is much cheaper than `cell` for
/// every y of one column.
pub fn cell_in(c: &Column, x: i32, y: i32, z: i32) -> Cell {
    if let Some(k) = overlay(x, y, z) {
        return k;
    }
    if c.zone == Zone::Plaza && y > c.top {
        if let Some(l) = landmark(x, y - c.top, z) {
            return l;
        }
    }
    if let Some(w) = c.water {
        if y > c.top && y <= w {
            return Cell::Block("water");
        }
    }
    if y > c.top + 1 || y < c.bottom {
        return Cell::Air;
    }
    match y {
        y if y == c.top + 1 => c.above,
        y if y == c.top => c.surface,
        y if c.zone != Zone::Rock && y >= c.top - 3 => Cell::Hook(&GARDEN_SOIL),
        _ => Cell::Block("stone"),
    }
}

/// Which part of the map (`x`, `z`) is in.
pub fn zone_at(x: i32, z: i32) -> Zone {
    column(x, z).map_or(Zone::Void, |c| c.zone)
}

/// Whether the layout owns a block name, so a break of it regrows (`GARDEN_PLAN.md` section 2). Player-placed blocks
/// are not in this list. Crops are handled by the farming rules, not here.
pub fn is_wild_prop(name: &str) -> bool {
    [
        "tall_grass",
        "bush",
        "sunflower",
        "trunk",
        "cobble",
        WILD_STUMP.want,
        WILD_BOULDER.want,
        WILD_BRAMBLE.want,
        WILD_WEEDS.want,
    ]
    .contains(&name)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::blocks::REGISTRY;

    fn has(n: &str) -> bool {
        REGISTRY.id_of(n).is_some()
    }

    fn all_columns() -> Vec<(i32, i32, Column)> {
        let mut v = Vec::new();
        for x in -BORDER_HALF..=BORDER_HALF {
            for z in -BORDER_HALF..=BORDER_HALF {
                if let Some(c) = column(x, z) {
                    v.push((x, z, c));
                }
            }
        }
        v
    }

    #[test]
    fn deterministic() {
        for (x, z) in [(3, 7), (-45, 60), (130, 4), (-91, 92), (20, -170)] {
            assert_eq!(column(x, z), column(x, z));
        }
        assert_eq!(hash(5, 9, 2), hash(5, 9, 2));
    }

    #[test]
    fn arrival_is_on_the_south_edge_facing_the_island() {
        assert_eq!(zone_at(SPAWN[0], SPAWN[2]), Zone::Plaza);
        assert_eq!(column(SPAWN[0], SPAWN[2]).unwrap().top, ENTRY_Y);
        assert_eq!(
            column(RETURN_PORTAL[0], RETURN_PORTAL[2]).unwrap().top,
            ENTRY_Y
        );
        assert_eq!(FACING, [0, -1]);
        // The portal is at the rim: a few blocks behind it the island ends.
        assert!(column(0, 230).is_none());
        // The whole island is ahead: the far side is far away to the north.
        assert!(column(0, -190).is_some());
    }

    #[test]
    fn portal_and_spawn_stay_clear() {
        for dx in -PORTAL_CLEAR..=PORTAL_CLEAR {
            for dz in -ARRIVAL_LINE..=PORTAL_CLEAR {
                if dx.abs() > 2 {
                    continue; // lanterns may stand beside the line
                }
                for dy in 1..=5 {
                    assert_eq!(
                        cell(SPAWN[0] + dx, ENTRY_Y + dy, SPAWN[2] + dz),
                        Cell::Air,
                        "{dx},{dz},{dy}"
                    );
                }
                let c = column(SPAWN[0] + dx, SPAWN[2] + dz).expect("ground");
                assert_eq!(c.top, ENTRY_Y);
            }
        }
        assert_eq!(RETURN_PORTAL, SPAWN);
    }

    #[test]
    fn everything_fits_inside_the_border_and_height_range() {
        let mut n = 0;
        for x in -BORDER_HALF..=BORDER_HALF {
            for z in [-BORDER_HALF, BORDER_HALF] {
                assert!(column(x, z).is_none() && column(z, x).is_none());
            }
        }
        let mut tallest = 0;
        for (x, z, c) in all_columns() {
            assert!(x.abs() < BORDER_HALF - 8 && z.abs() < BORDER_HALF - 8);
            assert!(c.bottom > VOID_RESCUE_Y, "{x},{z} bottom {}", c.bottom);
            assert!(c.top + 1 < TOP_Y);
            tallest = tallest.max(c.top);
            n += 1;
        }
        assert!(n > 100_000, "{n} columns");
        assert!(tallest > 90, "tallest {tallest}");
    }

    #[test]
    fn walkable_ground_steps_by_two_at_most() {
        for (x, z, c) in all_columns() {
            if matches!(c.zone, Zone::Rock | Zone::Pond) {
                continue;
            }
            for (dx, dz) in [(1, 0), (0, 1)] {
                if let Some(o) = column(x + dx, z + dz) {
                    if !matches!(o.zone, Zone::Rock | Zone::Pond) {
                        assert!((o.top - c.top).abs() <= 2, "{x},{z} {} vs {}", c.top, o.top);
                    }
                }
            }
        }
    }

    #[test]
    fn terrain_has_varied_heights_and_rock() {
        let tops: Vec<i32> = all_columns().into_iter().map(|c| c.2.top).collect();
        let (lo, hi) = (tops.iter().min().unwrap(), tops.iter().max().unwrap());
        assert!(*lo <= 66 && *hi >= 100, "{lo}..{hi}");
    }

    #[test]
    fn hearth_rows_are_ready_and_irrigated() {
        let (mut ripe, mut chan) = (0, 0);
        for (x, z, c) in all_columns() {
            if c.zone != Zone::HearthRows {
                continue;
            }
            match (c.surface, c.above) {
                (Cell::Block("wet_tilled_dirt"), Cell::Crop(_, s)) => {
                    assert_eq!(s, crops::RIPE, "{x},{z}");
                    ripe += 1;
                }
                (Cell::Block("wet_tilled_dirt"), Cell::Hook(h)) if *h == SCARECROW => {}
                (Cell::Hook(h), Cell::Air) if *h == IRRIGATION_CHANNEL => chan += 1,
                other => panic!("hearth cell {x},{z}: {other:?}"),
            }
        }
        assert!(ripe > 1000 && chan > 100, "{ripe} ripe, {chan} channel");
    }

    #[test]
    fn wildmeadow_is_raw_and_overgrown() {
        let (mut props, mut cells) = (0, 0);
        for (_, _, c) in all_columns() {
            if c.zone != Zone::Wildmeadow {
                continue;
            }
            assert_eq!(c.surface, Cell::Block("dirt"));
            assert!(!matches!(c.above, Cell::Crop(..)));
            cells += 1;
            if c.above != Cell::Air {
                props += 1;
            }
        }
        assert!(cells > 2000);
        let share = props as f64 / cells as f64;
        assert!((0.3..0.6).contains(&share), "{share}");
    }

    #[test]
    fn every_zone_exists() {
        let zones: Vec<Zone> = all_columns().into_iter().map(|c| c.2.zone).collect();
        for z in [
            Zone::Plaza,
            Zone::Avenue,
            Zone::Path,
            Zone::HearthRows,
            Zone::OrchardTerrace,
            Zone::Wildmeadow,
            Zone::RareBeds,
            Zone::Rock,
            Zone::Fallow,
            Zone::Wilds,
            Zone::Foothill,
            Zone::Building,
            Zone::Pond,
        ] {
            assert!(zones.contains(&z), "{z:?}");
        }
    }

    #[test]
    fn the_island_is_one_piece() {
        // Flood fill from the spawn reaches every column.
        use std::collections::HashSet;
        let all = all_columns();
        let mut seen: HashSet<(i32, i32)> = HashSet::new();
        let mut stack = vec![(SPAWN[0], SPAWN[2])];
        while let Some((x, z)) = stack.pop() {
            if column(x, z).is_none() || !seen.insert((x, z)) {
                continue;
            }
            stack.extend([(x + 1, z), (x - 1, z), (x, z + 1), (x, z - 1)]);
        }
        assert_eq!(seen.len(), all.len());
    }

    #[test]
    fn hooks_fall_back_to_blocks_that_exist() {
        for h in ALL_HOOKS {
            assert!(
                has(h.fallback),
                "{}: fallback {} missing",
                h.want,
                h.fallback
            );
        }
        for n in [
            "wet_tilled_dirt",
            "marble",
            "stone_brick",
            "lantern",
            "sunflower",
            "bush",
            "dirt",
            "stone",
            "dark_stone",
            "cobble",
            "plank_fence",
        ] {
            assert!(has(n), "{n}");
        }
    }

    #[test]
    fn a_hook_resolves_to_its_real_block_once_it_exists() {
        let h = Cell::Hook(&GARDEN_TURF);
        assert_eq!(h.name(&has), Some("grass"));
        assert_eq!(h.name(&|n| n == "garden_turf"), Some("garden_turf"));
    }

    #[test]
    fn resolved_cells_are_all_registry_blocks() {
        for (x, z, c) in all_columns().into_iter().step_by(11) {
            for y in [c.bottom, c.top - 2, c.top, c.top + 1] {
                if let Some(n) = cell(x, y, z).name(&has) {
                    assert!(has(n), "{n} at {x},{y},{z}");
                }
            }
        }
    }

    #[test]
    fn entry_landmark_is_a_structure() {
        assert_eq!(
            cell(6, ENTRY_Y + 2, ENTRY[1] + 1),
            Cell::Block("plank_fence")
        );
        assert_eq!(cell(6, ENTRY_Y + 3, ENTRY[1]), Cell::Hook(&NOTICE_BOARD));
        assert_eq!(cell(6, ENTRY_Y + 1, ENTRY[1]), Cell::Air);
    }

    #[test]
    fn buildings_stand_on_level_ground_with_real_blocks() {
        for b in BUILDINGS {
            let y0 = column(b.x, b.z).unwrap().top;
            assert_eq!(zone_at(b.x, b.z), Zone::Building);
            for dx in -(b.r as i32)..=(b.r as i32) {
                for dz in -(b.r as i32)..=(b.r as i32) {
                    if dist(dx, dz) <= b.r {
                        assert_eq!(column(b.x + dx, b.z + dz).unwrap().top, y0);
                    }
                }
            }
            let (mut solid, mut air) = (0, 0);
            for dy in 1..=20 {
                for dx in -13..=13 {
                    for dz in -13..=13 {
                        match cell(b.x + dx, y0 + dy, b.z + dz) {
                            Cell::Air => air += 1,
                            c => {
                                solid += 1;
                                if let Some(n) = c.name(&has) {
                                    assert!(has(n), "{n}");
                                }
                            }
                        }
                    }
                }
            }
            assert!(
                solid > 150 && air > 1000,
                "{:?} {solid} {air}",
                b.kind == Kind::Barn
            );
            // The door is open: the cell inside the south door is walkable (air above the floor).
            let door = match b.kind {
                Kind::Windmill => (0, 4),
                Kind::Barn | Kind::Silo => (0, 3),
                Kind::Shed => (0, 2),
            };
            assert_eq!(cell(b.x + door.0, y0 + 1, b.z + door.1), Cell::Air);
            assert_eq!(cell(b.x + door.0, y0 + 2, b.z + door.1), Cell::Air);
        }
    }

    #[test]
    fn the_coast_is_wild_and_has_old_oaks() {
        let field = [
            Zone::HearthRows,
            Zone::OrchardTerrace,
            Zone::Wildmeadow,
            Zone::RareBeds,
        ];
        for (x, z, c) in all_columns() {
            if R_ISLAND - edge_r(x, z) < 22.0 {
                assert!(!field.contains(&c.zone), "{x},{z} {:?}", c.zone);
            }
        }
        let t = trees();
        assert!(t.len() >= 20, "{} trees", t.len());
        let mut trunk = 0;
        let mut leaf = 0;
        for tr in t.values() {
            assert_eq!(zone_at(tr.x, tr.z), Zone::Wilds);
            for dy in 1..=tr.h + 12 {
                match cell(tr.x, tr.y0 + dy, tr.z) {
                    Cell::Block("trunk") => trunk += 1,
                    Cell::Block("leaf") | Cell::Block("light_leaf") => leaf += 1,
                    _ => {}
                }
            }
            // The trunk starts on solid ground and is 3 wide.
            assert_eq!(cell(tr.x + 1, tr.y0 + 5, tr.z + 1), Cell::Block("trunk"));
        }
        assert!(trunk > 400 && leaf > 20, "{trunk} {leaf}");
    }

    #[test]
    fn mountains_rise_through_foothills() {
        let zones: Vec<Zone> = all_columns().into_iter().map(|c| c.2.zone).collect();
        assert!(zones.contains(&Zone::Foothill) && zones.contains(&Zone::Wilds));
        // Walking north along x = 40 from the fields: foothill before rock, rock never directly after farmland.
        let mut last = zone_at(40, 0);
        for z in (-205..0).rev() {
            let zn = zone_at(40, z);
            if zn == Zone::Rock {
                assert!(
                    matches!(last, Zone::Foothill | Zone::Rock | Zone::Void),
                    "{z}: {last:?}"
                );
            }
            last = zn;
        }
    }

    #[test]
    fn the_void_is_air() {
        assert_eq!(cell(250, GROUND_Y, 250), Cell::Air);
        assert_eq!(cell(0, GROUND_Y - 80, 0), Cell::Air);
        assert!(is_wild_prop("tall_grass") && !is_wild_prop("plank"));
    }
}
