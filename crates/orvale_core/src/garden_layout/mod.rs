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
//!   * The land is a smooth height field (a bowl with hills, ridges and knolls) cut into flat terraces with 1-block
//!     risers that follow the contours. A grassy foothill band and ledged cliffs form the mountains on the north side;
//!     the other coasts are a wild band of grass, vegetation and old oaks.
//!   * Fields are warped Voronoi cells in three sizes, with winding paths and verges between them and a meandering
//!     avenue from the entry. A field's tier is its distance from the centre: Hearth Rows (ready, irrigated, ripe
//!     crops), Orchard Terrace, Wildmeadow (raw dirt with wild props, the clear-your-own-field zone) and Rare Beds,
//!     with sunflower beds, stubble and meadows among them.
//!   * Ponds, a flat aqueduct with a waterfall off the coast, ten buildings and the oaks.
//!
//! Blocks that do not exist yet are `Hook`s: a named slot with a fallback block that exists today. When the block lands
//! in the registry, `Cell::name` returns it with no change here.
//!
//! The file is split by who edits what, so threads do not collide: `mountains.rs` (rock rim, foothills, cliffs, snow),
//! `underside.rs` (how deep and what shape the island is below), `water.rs` (ponds, aqueduct, waterfall, lakes),
//! `trees.rs` (old oaks and other trees), `buildings.rs`, `fields.rs` (field layout and contents). This file holds the
//! shared constants, hooks, noise helpers, the terrain height field, `column` (which asks each module in turn) and the
//! tests. A new module adds a `mod`, one `use`, and one early-out line in `column` or `overlay`.
use crate::crops::{self, Crop};

#[cfg(test)]
mod audit;
#[cfg(test)]
mod audit_buildings;
#[cfg(test)]
mod audit_rotate;
mod barns;
mod buildings;
mod connectors;
mod cookhouse;
mod details;
mod farmsteads;
pub mod festival;
mod fields;
pub mod fletcher;
mod greenhouse;
pub mod grower_homestead;
mod kit;
pub mod livestock;
mod memo;
mod mountains;
pub mod old_oak;
mod orchard;
mod palette;
mod plaza_trees;
mod roof;
pub mod sites;
mod rotate;
pub use rotate::{world_col, world_step};
pub mod market;
pub mod study;
mod trees;
pub mod underside;
pub mod weaver;

use buildings::*;
use details::*;
use fields::*;
use mountains::*;
use trees::*;
use underside::*;

pub use trees::{canopy_top, tree_positions};

/// Half the width of the square world border, in blocks. The island (radius about 205) fits with room to spare.
pub const BORDER_HALF: i32 = 256;

/// The y of the flat bowl at the centre. Plots and paths rise above it toward the rim.
pub const GROUND_Y: i32 = 128;

/// The (x, z) of the middle of the entry pad on the south edge.
pub const ENTRY: [i32; 2] = [0, 192];

/// The y of the entry pad's top layer (the floor).
pub const ENTRY_Y: i32 = 131;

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
pub const TOP_Y: i32 = 214;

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
    IRRIGATION_CHANNEL_Z = "irrigation_channel_z", "water";
    IRRIGATION_CHANNEL_WET = "irrigation_channel_wet", "water";
    IRRIGATION_CHANNEL_Z_WET = "irrigation_channel_z_wet", "water";
    IRRIGATION_FALL_XP = "irrigation_fall_xp", "water";
    IRRIGATION_FALL_XN = "irrigation_fall_xn", "water";
    IRRIGATION_FALL_ZP = "irrigation_fall_zp", "water";
    IRRIGATION_FALL_ZN = "irrigation_fall_zn", "water";
    IRRIGATION_FALL_XP_TOP = "irrigation_fall_xp_top", "water";
    IRRIGATION_FALL_XN_TOP = "irrigation_fall_xn_top", "water";
    IRRIGATION_FALL_ZP_TOP = "irrigation_fall_zp_top", "water";
    IRRIGATION_FALL_ZN_TOP = "irrigation_fall_zn_top", "water";
    IRRIGATION_FED_XP = "irrigation_channel_fed_xp", "water";
    IRRIGATION_FED_XN = "irrigation_channel_fed_xn", "water";
    IRRIGATION_FED_ZP = "irrigation_channel_fed_zp", "water";
    IRRIGATION_FED_ZN = "irrigation_channel_fed_zn", "water";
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
    let low = low_h(x, z);
    let k = sstep(0.2, 2.0, lift(x, z));
    let land = low + 2.0 * k;
    let w = sstep(18.0, 48.0, dist(x - ENTRY[0], z - ENTRY[1]));
    let entry_raw = (ENTRY_Y - GROUND_Y) as f64;
    entry_raw + (land - entry_raw) * w
}

/// The lowland height above `GROUND_Y` before mountains: bowl, hills, ridges and knolls.
pub(super) fn low_h(x: i32, z: i32) -> f64 {
    let (fx, fz) = (x as f64, z as f64);
    let d = dist(x, z) / R_ISLAND;
    let bowl = (3.0 + 11.0 * north(z)) * sstep(0.25, 0.78, d);
    let n = 0.6 * vnoise(fx / 38.0, fz / 38.0, 6)
        + 0.25 * vnoise(fx / 17.0, fz / 17.0, 11)
        + 0.15 * vnoise(fx / 8.0, fz / 8.0, 12);
    let ridge = 3.0 * (1.0 - (2.0 * vnoise(fx / 55.0, fz / 55.0, 13) - 1.0).abs());
    let knoll = 4.0 * sstep(0.74, 0.9, vnoise(fx / 25.0, fz / 25.0, 14));
    let hills = (6.0 * (n - 0.5) + ridge + knoll - 1.5) * sstep(0.08, 0.35, d);
    // Calmer land round the lakes, so the water's banks can meet it without cliffs.
    let calm = LAKE_CALM
        .iter()
        .map(|&(cx, cz, r)| sstep(r, r * 0.45, dist(x - cx, z - cz)))
        .fold(0.0, f64::max);
    bowl + hills * (1.0 - 0.8 * calm)
}

/// Lake centres and the radius over which the land is calmed (kept in step with `garden_water`'s lake list).
const LAKE_CALM: [(i32, i32, f64); 5] = [
    (-42, -168, 60.0),
    (96, -92, 60.0),
    (-72, 12, 70.0),
    (-68, 150, 80.0),
    (104, 58, 70.0),
];

/// The y of the top ground layer: the height field cut into terraces. Each terrace is flat and the risers between
/// them are one block, so the steps follow the contours of the land instead of a grid.
fn ground_natural(x: i32, z: i32) -> i32 {
    thread_local!(static MEMO: memo::Memo<i32> = const { memo::Memo::new() });
    MEMO.with(|m| m.get(x, z, || ground_natural_fresh(x, z)))
}

fn ground_natural_fresh(x: i32, z: i32) -> i32 {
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

/// The column at (`x`, `z`), or `None` for open void.
pub fn column(x: i32, z: i32) -> Option<Column> {
    thread_local!(static MEMO: memo::Memo<Option<Column>> = const { memo::Memo::new() });
    MEMO.with(|m| m.get(x, z, || column_fresh(x, z)))
}

fn column_fresh(x: i32, z: i32) -> Option<Column> {
    let mut c = column_impl(x, z, true)?;
    // A reserved feature site (`sites`) has its crops, verge walls and hedges cleared to turf for its owner to fill;
    // paths, channels and water stay, so nothing upstream is cut off.
    if sites::site_at(x, z, 0).is_some() {
        let farm = matches!(
            c.zone,
            Zone::HearthRows | Zone::OrchardTerrace | Zone::RareBeds | Zone::Fallow
        ) || (c.zone == Zone::Path && !palette::is_path_surface(c.surface));
        let channel = matches!(c.surface, Cell::Hook(h) if h.want.contains("irrigation"));
        if farm && !channel && c.water.is_none() {
            c.surface = Cell::Hook(&GARDEN_TURF);
            c.above = Cell::Air;
        }
    }
    Some(c)
}

/// `column` without the door paths (the door paths are found by walking `column_bare`).
fn column_bare(x: i32, z: i32) -> Option<Column> {
    column_impl(x, z, false)
}

fn is_walkway_bare(x: i32, z: i32) -> bool {
    column_bare(x, z).is_some_and(|c| match c.zone {
        Zone::Avenue | Zone::Plaza => true,
        Zone::Path => palette::is_path_surface(c.surface),
        _ => false,
    })
}

fn column_impl(x: i32, z: i32, with_doors: bool) -> Option<Column> {
    let mut c = column_ground(x, z, with_doors)?;
    let stays = |n: &str| {
        n.ends_with("_wall")
            || n.ends_with("_fence")
            || n.starts_with("potted_")
            || n == "lantern"
    };
    let plant = match c.above {
        Cell::Air | Cell::Crop(..) => false,
        Cell::Block(n) => !stays(n),
        _ => true,
    };
    if plant && by_yard_wall(x, z) {
        c.above = Cell::Air;
    }
    Some(c)
}

fn column_ground(x: i32, z: i32, with_doors: bool) -> Option<Column> {
    let er = edge_r(x, z);
    if er > R_ISLAND {
        return None;
    }
    let inside = R_ISLAND - er;
    let on_site = BUILDINGS.iter().any(|b| dist(x - b.x, z - b.z) < b.r + 5.0);
    if let Some(top) = mountains::top(x, z).filter(|_| !on_site) {
        let surface = mountains::surface(x, z, top);
        return Some(Column {
            zone: Zone::Rock,
            top,
            surface,
            above: Cell::Air,
            bottom: bottom_for(x, z, top, inside),
            water: None,
        });
    }
    let top = ground_h(x, z);
    let bottom = bottom_for(x, z, top, inside);
    let mk = |zone, surface, above| Column {
        zone,
        top,
        surface,
        above,
        bottom,
        water: None,
    };
    if let Some(surface) = building_ground(x, z) {
        return Some(mk(Zone::Building, surface, Cell::Air));
    }
    if study::walk(x, z) {
        return Some(mk(Zone::Path, Cell::Block("cobble"), Cell::Air));
    }
    if with_doors {
        if let Some((surface, above)) = connectors::at(x, z, top) {
            return Some(mk(Zone::Path, surface, above));
        }
    }
    let (ex, ez) = (x - ENTRY[0], z - ENTRY[1]);
    if d2(ex, ez) <= PAD_R * PAD_R {
        let above = if palette::LANTERNS.contains(&(ex, ez)) {
            Cell::Block("lantern")
        } else if let Some((_, pot)) = palette::POTS.iter().find(|(c, _)| *c == (ex, ez)) {
            Cell::Block(pot)
        } else {
            Cell::Air
        };
        let (mut surface, mut flora) = palette::plaza(x, z, ex, ez);
        if above != Cell::Air {
            // A lantern stands on paving, never on a grass patch.
            surface = Cell::Block("stone_brick");
            flora = above;
        }
        return Some(mk(Zone::Plaza, surface, flora));
    }
    let wild_w = 24.0 + 14.0 * vnoise(x as f64 / 40.0, z as f64 / 40.0, 41);
    let hh = hash(x, z, 2) % 100;
    let on_avenue = z < ENTRY[1] && z > -140 && (x as f64 - avenue_x(z)).abs() <= 1.6;
    if !on_avenue {
        if let Some((surface, above)) = foothill_cells(x, z, hh) {
            return Some(mk(Zone::Foothill, surface, above));
        }
    }
    if !on_avenue && inside < wild_w {
        let (surface, above) = palette::wilds(x, z, hh);
        return Some(mk(Zone::Wilds, surface, above));
    }
    let shoulder =
        !on_avenue && z < ENTRY[1] - 4 && z > -140 && (x as f64 - avenue_x(z)).abs() <= 2.6;
    if on_avenue {
        return Some(mk(Zone::Avenue, palette::avenue(x, z), Cell::Air));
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
    if shoulder && f.edge < verge_w {
        return Some(mk(Zone::Path, palette::avenue_shoulder(x, z), Cell::Air));
    }
    if f.edge < path_w {
        return Some(mk(
            Zone::Path,
            palette::path(x, z, f.edge, path_w),
            Cell::Air,
        ));
    }
    if f.edge < verge_w {
        let kind = field_kind(f.id, f.seed);
        let roll = hash(f.id.0, f.id.1, 30) % 100;
        let farmed = !matches!(kind, Plot::Wild | Plot::Meadow);
        if f.edge >= fence_w && h % 11 != 0 {
            if roll < 30 && farmed && owns_boundary(f.id, x, z) {
                return Some(mk(
                    Zone::Path,
                    Cell::Hook(&GARDEN_TURF),
                    Cell::Block(if roll % 3 == 0 {
                        palette::wall(h)
                    } else {
                        "plank_fence"
                    }),
                ));
            }
            if (52..64).contains(&roll) && farmed && owns_boundary(f.id, x, z) {
                return Some(mk(
                    Zone::Path,
                    Cell::Hook(&GARDEN_TURF),
                    Cell::Block(palette::wall(h)),
                ));
            }
            if (30..52).contains(&roll) && !matches!(kind, Plot::Wild) {
                return Some(mk(Zone::Path, Cell::Hook(&GARDEN_TURF), Cell::Hook(&HEDGE)));
            }
        }
        let above = match h % 14 {
            1 | 2 => Cell::Hook(&WILD_WEEDS),
            _ => palette::verge(x, z, h / 14),
        };
        return Some(mk(Zone::Path, Cell::Hook(&GARDEN_TURF), above));
    }
    let p = field_kind(f.id, f.seed);
    let (surface, above) = field_cells(p, &f, x, z);
    Some(mk(plot_zone(p), surface, above))
}

/// Two fields that face each other across a path never both wall their edge: only the one with the lower id builds
/// it, so a wall or fence is one perimeter line round a field and never a doubled pair along a path (21 Dec).
fn owns_boundary(id: (i32, i32), x: i32, z: i32) -> bool {
    const PROBES: [(i32, i32); 8] = [
        (7, 0),
        (-7, 0),
        (0, 7),
        (0, -7),
        (5, 5),
        (-5, 5),
        (5, -5),
        (-5, -5),
    ];
    PROBES.iter().all(|&(dx, dz)| {
        let o = field_at(x + dx, z + dz).id;
        o == id || id < o
    })
}

/// True where the layout's column is a walkable path, avenue or plaza cell (not a verge or a field). The aqueduct leaves
/// headroom over these so a path never runs into a pier.
pub fn is_walkway(x: i32, z: i32) -> bool {
    column(x, z).is_some_and(|c| match c.zone {
        Zone::Avenue | Zone::Plaza => true,
        Zone::Path => palette::is_path_surface(c.surface),
        _ => false,
    })
}

/// The top ground block of the layout's column at (`x`, `z`), if there is one.
pub fn ground_top(x: i32, z: i32) -> Option<i32> {
    column(x, z).map(|c| c.top)
}

/// What is at (`x`, `y`, `z`). To read many cells of one column, call `column` once and use `cell_in`.
pub fn cell(x: i32, y: i32, z: i32) -> Cell {
    match column(x, z) {
        Some(c) => cell_in(&c, x, y, z),
        None => overlay(x, y, z).unwrap_or(Cell::Air),
    }
}

/// Which passes of `overlay` can put anything in a column: most columns have none, and each pass costs a lookup a cell.
#[derive(Clone, Copy)]
struct Reaches {
    water: bool,
    detail: bool,
    building: bool,
}

fn reaches(x: i32, z: i32) -> Reaches {
    thread_local!(static MEMO: memo::Memo<Reaches> = const { memo::Memo::new() });
    MEMO.with(|m| {
        m.get(x, z, || Reaches {
            water: crate::garden_water::network().touches(x, z),
            detail: details::reaches(x, z),
            building: buildings::reaches(x, z),
        })
    })
}

/// Buildings, the aqueduct and trees: the things that stand above or cut through the columns.
fn overlay(x: i32, y: i32, z: i32) -> Option<Cell> {
    let near = reaches(x, z);
    // A tree's wood stands where the bank blend only clears air or sets grass, so a root at the water's edge is not cut
    // off its foot.
    let wet = near
        .water
        .then(|| crate::garden_water::overlay(x, y, z))
        .flatten();
    if matches!(wet, Some(Cell::Air | Cell::Block("tall_grass"))) {
        if let Some(w @ Cell::Block(b)) = tree_cell(x, y, z) {
            if !b.contains("leaf") {
                return Some(w);
            }
        }
    }
    wet.or_else(|| near.detail.then(|| detail_cell(x, y, z)).flatten())
        .or_else(|| plaza_trees::cell(x, y, z))
        .or_else(|| near.building.then(|| building_cell(x, y, z)).flatten())
        .or_else(|| tree_cell(x, y, z))
}

/// The cell at (`x`, `y`, `z`) given that column's data `c` (from `column(x, z)`), which is much cheaper than `cell` for
/// every y of one column.
pub fn cell_in(c: &Column, x: i32, y: i32, z: i32) -> Cell {
    ColumnCells::new(c, x, z).at(y)
}

/// One column's cells, asked one y after another: what is the same for the whole column is worked out once.
pub struct ColumnCells<'a> {
    c: &'a Column,
    x: i32,
    z: i32,
    fall: Option<Option<FallInto>>,
}

impl<'a> ColumnCells<'a> {
    pub fn new(c: &'a Column, x: i32, z: i32) -> Self {
        let fall = None;
        Self { c, x, z, fall }
    }

    /// The little waterfall that lands here, found the first time a cell needs it.
    fn fall(&mut self) -> Option<FallInto> {
        *self
            .fall
            .get_or_insert_with(|| fall_into(self.c, self.x, self.z))
    }

    /// The cell at `y`: `cell_in`.
    pub fn at(&mut self, y: i32) -> Cell {
        let k = raw_cell_in(self.c, self.x, y, self.z);
        if let Cell::Hook(h) = k {
            let along_z = h.want == IRRIGATION_CHANNEL_Z.want;
            // Every Garden channel is generated full: they are their own infinite water source (Nate, 18 Dec).
            if along_z || h.want == IRRIGATION_CHANNEL.want {
                if let Some(f) = self.fall() {
                    if y == self.c.top && f.fed {
                        return Cell::Hook(fed_hook(f.along_z, f.positive));
                    }
                }
                return Cell::Hook(if along_z {
                    &IRRIGATION_CHANNEL_Z_WET
                } else {
                    &IRRIGATION_CHANNEL_WET
                });
            }
        }
        if k == Cell::Air {
            if let Some(f) = self.fall() {
                if y >= f.lo && y <= f.hi {
                    return Cell::Hook(fall_hook(f.along_z, f.positive, y == f.hi));
                }
            }
        }
        k
    }
}

/// A little waterfall that lands in a column: the ribbon cells `lo..=hi`, the way it flows, and whether it lands on a
/// channel (whose first cell then shows the fall running into it) or on water.
#[derive(Clone, Copy)]
struct FallInto {
    lo: i32,
    hi: i32,
    along_z: bool,
    positive: bool,
    fed: bool,
}

fn fall_hook(along_z: bool, positive: bool, top: bool) -> &'static Hook {
    match (top, along_z, positive) {
        (false, false, true) => &IRRIGATION_FALL_XP,
        (false, false, false) => &IRRIGATION_FALL_XN,
        (false, true, true) => &IRRIGATION_FALL_ZP,
        (false, true, false) => &IRRIGATION_FALL_ZN,
        (true, false, true) => &IRRIGATION_FALL_XP_TOP,
        (true, false, false) => &IRRIGATION_FALL_XN_TOP,
        (true, true, true) => &IRRIGATION_FALL_ZP_TOP,
        (true, true, false) => &IRRIGATION_FALL_ZN_TOP,
    }
}

fn fed_hook(along_z: bool, positive: bool) -> &'static Hook {
    match (along_z, positive) {
        (false, true) => &IRRIGATION_FED_XP,
        (false, false) => &IRRIGATION_FED_XN,
        (true, true) => &IRRIGATION_FED_ZP,
        (true, false) => &IRRIGATION_FED_ZN,
    }
}

/// Whether a column's surface is a Garden channel, and which way it runs.
fn channel_axis(c: &Column, x: i32, z: i32) -> Option<bool> {
    match raw_cell_in(c, x, c.top, z) {
        Cell::Hook(h) if h.want == IRRIGATION_CHANNEL.want => Some(false),
        Cell::Hook(h) if h.want == IRRIGATION_CHANNEL_Z.want => Some(true),
        _ => None,
    }
}

/// The waterfall that lands in column (`x`, `z`), if a generated channel ends beside it, higher up, with nothing in
/// between: the same rule as `irrigation::change` applies to a built world, so the world agrees with what it generated.
/// The answer is a pure function of the layout and is remembered, because it is asked for every cell of the column.
fn fall_into(c: &Column, x: i32, z: i32) -> Option<FallInto> {
    use std::collections::HashMap;
    use std::sync::{Mutex, OnceLock};
    let landing_axis = channel_axis(c, x, z);
    if landing_axis.is_none() && c.water.is_none() && crate::garden_water::footprint(x, z).is_none()
    {
        return None;
    }
    static MEMO: OnceLock<Mutex<HashMap<(i32, i32), Option<FallInto>>>> = OnceLock::new();
    let memo = MEMO.get_or_init(Default::default);
    if let Some(&f) = memo.lock().unwrap().get(&(x, z)) {
        return f;
    }
    // A channel lands the fall on its own top; water on its highest water cell (a pond or an overlay stream or lake).
    let base = if landing_axis.is_some() {
        Some(c.top)
    } else {
        (c.top - 8..=c.top + 60)
            .rev()
            .find(|&y| raw_cell_in(c, x, y, z) != Cell::Air)
            .filter(|&y| raw_cell_in(c, x, y, z) == Cell::Block("water"))
    };
    let mut found = None;
    let Some(base) = base else {
        memo.lock().unwrap().insert((x, z), None);
        return None;
    };
    'search: for along_z in [false, true] {
        if landing_axis.is_some_and(|a| a != along_z) {
            continue;
        }
        for flow in [1, -1] {
            let (dx, dz) = if along_z { (0, flow) } else { (flow, 0) };
            let Some(c2) = column(x - dx, z - dz) else {
                continue;
            };
            if channel_axis(&c2, x - dx, z - dz) != Some(along_z)
                || c2.top <= base
                || c2.top - base > 60
            {
                continue;
            }
            // Nothing in the way between the landing and the high channel's level.
            if (base + 1..=c2.top).any(|y| raw_cell_in(c, x, y, z) != Cell::Air) {
                continue;
            }
            // The high run must end here: the cell beside it at its own level is the (clear) ribbon top.
            found = Some(FallInto {
                lo: base + 1,
                hi: c2.top,
                along_z,
                positive: flow > 0,
                fed: landing_axis.is_some(),
            });
            break 'search;
        }
    }
    memo.lock().unwrap().insert((x, z), found);
    found
}

fn raw_cell_in(c: &Column, x: i32, y: i32, z: i32) -> Cell {
    if let Some(k) = overlay(x, y, z) {
        return k;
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
        _ => crate::garden_underside::cell(x, y, z, c.top, R_ISLAND - edge_r(x, z), c.bottom)
            .unwrap_or(Cell::Block("stone")),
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
        "cobble_wall",
        "mossy_cobble_wall",
        "stone_brick_wall",
        "fern",
        "bracken",
        "mushroom",
        "daisy_white",
        "daisy_pink",
        "poppy_orange",
        "marigold",
        "lavender",
        "bluebell",
        "aster",
        "foxglove",
        "clover",
        "yarrow",
        "heather",
        "rose",
        "flower_blue",
        "flower_yellow",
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

    pub(super) fn all_columns_pub() -> Vec<(i32, i32, Column)> {
        all_columns()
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

    /// `overlay` skips a pass where `reaches` says it has nothing: that must be true of every cell of the column.
    #[test]
    fn a_skipped_pass_has_nothing_to_place() {
        let mut skipped = 0;
        for x in (-BORDER_HALF..=BORDER_HALF).step_by(2) {
            for z in -BORDER_HALF..=BORDER_HALF {
                let near = reaches(x, z);
                for y in (60..190).step_by(3).chain(ENTRY_Y - 2..ENTRY_Y + 6) {
                    if !near.water {
                        assert_eq!(crate::garden_water::overlay(x, y, z), None, "{x},{y},{z}");
                    }
                    if !near.detail {
                        assert_eq!(detail_cell(x, y, z), None, "{x},{y},{z}");
                    }
                    if !near.building {
                        assert_eq!(building_cell(x, y, z), None, "{x},{y},{z}");
                        skipped += 1;
                    }
                }
            }
        }
        assert!(skipped > 1_000_000, "{skipped}");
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
        assert!(*lo <= GROUND_Y + 2 && *hi >= GROUND_Y + 36, "{lo}..{hi}");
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
                // Soil out of reach of the field's own channels stays bare.
                (Cell::Hook(h), _) if *h == GARDEN_TURF => {}
                (Cell::Hook(h), Cell::Air)
                    if [
                        IRRIGATION_CHANNEL.want,
                        IRRIGATION_CHANNEL_Z.want,
                        IRRIGATION_CHANNEL_WET.want,
                        IRRIGATION_CHANNEL_Z_WET.want,
                    ]
                    .contains(&h.want) =>
                {
                    chan += 1
                }
                other => panic!("hearth cell {x},{z}: {other:?}"),
            }
        }
        assert!(ripe > 1000 && chan > 100, "{ripe} ripe, {chan} channel");
    }

    /// Channels start wet only when water touches their run, and the answer does not depend on the order asked.
    #[test]
    fn field_channels_start_wet_only_beside_water() {
        let (mut dry, mut wet) = (0, 0);
        for (x, z, c) in all_columns() {
            if !matches!(c.surface, Cell::Hook(h) if h.want.starts_with("irrigation_channel")) {
                continue;
            }
            let k = cell_in(&c, x, c.top, z);
            assert_eq!(k, cell_in(&c, x, c.top, z), "{x},{z} is stable");
            match k {
                Cell::Hook(h) if h.want.ends_with("_wet") => wet += 1,
                _ => dry += 1,
            }
        }
        eprintln!("field channels: {dry} dry, {wet} wet");
        assert!(dry > 100, "{dry}");
    }

    /// Generated falls: where a generated channel ends above a lower channel or water, the ribbon cells exist from the
    /// start and the built world's own rule (`irrigation::change`) agrees with them.
    #[test]
    fn generated_channel_falls_have_ribbons() {
        let (mut ribbons, mut fed) = (0, 0);
        for (x, z, c) in all_columns() {
            let Some(f) = fall_into(&c, x, z) else {
                continue;
            };
            for y in f.lo..=f.hi {
                match cell_in(&c, x, y, z) {
                    Cell::Hook(h) if h.want.starts_with("irrigation_fall_") => ribbons += 1,
                    other => panic!("{x},{y},{z}: {other:?} in a fall"),
                }
            }
            if f.fed {
                assert!(
                    matches!(cell_in(&c, x, c.top, z), Cell::Hook(h) if h.want.starts_with("irrigation_channel_fed_"))
                );
                fed += 1;
            }
        }
        // The built world's rule agrees: nothing in a generated fall wants to change.
        let has = |n: &str| crate::blocks::REGISTRY.id_of(n).is_some();
        let get = |p: [i32; 3]| {
            let Some(c) = column(p[0], p[2]) else {
                return 0;
            };
            cell_in(&c, p[0], p[1], p[2])
                .name(&has)
                .and_then(|n| crate::blocks::REGISTRY.id_of(n))
                .unwrap_or(0)
        };
        for (x, z, c) in all_columns() {
            let Some(f) = fall_into(&c, x, z) else {
                continue;
            };
            for y in f.lo..=f.hi {
                assert_eq!(
                    crate::irrigation::change(get, [x, y, z]),
                    None,
                    "ribbon {x},{y},{z}"
                );
            }
            if f.fed {
                assert_eq!(
                    crate::irrigation::change(get, [x, c.top, z]),
                    None,
                    "landing {x},{z}"
                );
            }
        }
        eprintln!("falls: {ribbons} ribbon cells, {fed} landings on channels");
        assert!(ribbons > 0, "the Garden generates at least one fall");
    }

    #[test]
    fn wildmeadow_is_raw_and_overgrown() {
        let (mut props, mut cells) = (0, 0);
        for (_, _, c) in all_columns() {
            if c.zone != Zone::Wildmeadow {
                continue;
            }
            assert!(
                matches!(c.surface, Cell::Block("dirt" | "coarse_dirt")),
                "{:?}",
                c.surface
            );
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
    fn entry_pad_has_no_signboard() {
        // The oak notice board east of the spawn is gone (Nate, 21 Dec): the pad is open.
        for dy in 1..=4 {
            assert_eq!(cell(6, ENTRY_Y + dy, ENTRY[1]), Cell::Air);
        }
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
                Kind::GreatBarn => (0, 5),
                Kind::Well => (0, 0),
                Kind::Study => (0, 3),
                Kind::Cookhouse => (0, 2),
                Kind::Weaver => (0, 3),
                Kind::GrowerHome => (0, 4),
                Kind::Fletcher => (0, 3),
                // The gate itself stands at 4; the cell before it must be open.
                Kind::Paddock => (0, 5),
                Kind::Greenhouse => (0, 5),
                Kind::Orchard => (0, 0),
                Kind::Market => (0, 3),
                Kind::Festival => (0, 3),
            };
            // A turned building has its door on the side it faces.
            let (wx, wz) = b.face.to_world(door.0, door.1);
            assert_eq!(cell(b.x + wx, y0 + 1, b.z + wz), Cell::Air);
            assert_eq!(cell(b.x + wx, y0 + 2, b.z + wz), Cell::Air);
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
        let old: Vec<&Tree> = forest()
            .all()
            .iter()
            .filter(|t| t.species == Species::OldOak)
            .collect();
        assert!(old.len() >= 25, "{} old oaks", old.len());
        let (mut trunk, mut leaf) = (0, 0);
        for tr in &old {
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
    fn trees_grow_everywhere_they_should() {
        use std::collections::BTreeMap;
        let mut by: BTreeMap<String, usize> = BTreeMap::new();
        for t in forest().all() {
            *by.entry(format!("{:?}", t.species)).or_default() += 1;
            // Every tree stands on ground and has a trunk block just above it.
            assert!(column(t.x, t.z).is_some());
            assert!(matches!(
                cell(t.x, t.y0 + 1, t.z),
                Cell::Block("trunk") | Cell::Block("birch")
            ));
        }
        assert!(by.len() == 5, "{by:?}");
        assert!(forest().all().len() > 350, "{} trees", forest().all().len());
        // The arrival line stays clear of trunks.
        for dz in -ARRIVAL_LINE..=2 {
            for dy in 1..=6 {
                assert_eq!(cell(SPAWN[0], ENTRY_Y + dy, SPAWN[2] + dz), Cell::Air);
            }
        }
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
