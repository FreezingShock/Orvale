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
    WILD_STUMP = "stump", "trunk";
    WILD_BOULDER = "boulder_moss", "cobble";
    WILD_BRAMBLE = "thornbush", "bush";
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
}

/// What a plot is planted with.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Plot {
    Ready(Crop),
    Orchard,
    Wild,
    Rare,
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

fn plot_kind(px: i32, pz: i32) -> Plot {
    let r = dist(px * 10 + 5, pz * 10 + 5);
    if r <= 60.0 {
        Plot::Ready(Crop::ALL[(hash(px, pz, 1) % Crop::ALL.len() as u64) as usize])
    } else if r <= 100.0 {
        Plot::Orchard
    } else if r <= 140.0 {
        Plot::Wild
    } else {
        Plot::Rare
    }
}

fn plot_zone(p: Plot) -> Zone {
    match p {
        Plot::Ready(_) => Zone::HearthRows,
        Plot::Orchard => Zone::OrchardTerrace,
        Plot::Wild => Zone::Wildmeadow,
        Plot::Rare => Zone::RareBeds,
    }
}

/// The ground block and the thing above it for local plot cell (`lx`, `lz` in 1..=8). `h` picks props.
fn plot_cells(p: Plot, lx: i32, lz: i32, h: u64) -> (Cell, Cell) {
    let channel = lz == 4;
    match p {
        Plot::Ready(_) | Plot::Rare if channel => (Cell::Hook(&IRRIGATION_CHANNEL), Cell::Air),
        Plot::Ready(c) => {
            let above = if (lx, lz) == (6, 6) && h % 4 == 0 {
                Cell::Hook(&SCARECROW)
            } else {
                Cell::Crop(c, crops::RIPE)
            };
            (Cell::Block("wet_tilled_dirt"), above)
        }
        Plot::Rare => {
            let crop = if (lx + lz) % 2 == 0 {
                &GILDED_MAIZE
            } else {
                &FROSTBLOOM
            };
            (Cell::Block("wet_tilled_dirt"), Cell::Hook(crop))
        }
        Plot::Orchard => {
            let above = match (lx, lz) {
                (4, 4) => Cell::Hook(&ORCHARD_TREE),
                (2, 2) | (6, 2) | (2, 6) | (6, 6) => Cell::Hook(&BERRY_BUSH),
                _ if h % 7 == 0 => Cell::Block("sunflower"),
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

/// The y of a plot's flat top: the bowl at 64 rising gently toward the rim, more on the north side. Steps between
/// neighbouring plots are 2 blocks at most. The entry pad and its surroundings are one fixed level.
fn tile_h(px: i32, pz: i32) -> i32 {
    let (cx, cz) = (px * 10 + 5, pz * 10 + 5);
    if dist(cx - ENTRY[0], cz - ENTRY[1]) < 24.0 {
        return ENTRY_Y;
    }
    let d = dist(cx, cz) / R_ISLAND;
    let b = north(cz);
    let base = (3.0 + 11.0 * b) * sstep(0.25, 0.78, d)
        + 2.5 * (vnoise(cx as f64 / 45.0, cz as f64 / 45.0, 6) - 0.5) * sstep(0.2, 0.5, d);
    GROUND_Y + (base + 0.5).floor() as i32
}

/// The y of the top ground layer at a cell: the plot's own height inside a plot, the lowest neighbouring plot on a
/// path or avenue.
fn ground_h(x: i32, z: i32) -> i32 {
    if dist(x - ENTRY[0], z - ENTRY[1]) <= PAD_R as f64 + 1.5 {
        return ENTRY_Y;
    }
    let (px, pz) = (x.div_euclid(10), z.div_euclid(10));
    let (lx, lz) = (x.rem_euclid(10), z.rem_euclid(10));
    let xs: &[i32] = if x.abs() <= 1 {
        &[-1, 0]
    } else if lx == 0 {
        &[px - 1, px]
    } else if lx == 9 {
        &[px, px + 1]
    } else {
        &[px]
    };
    let zs: &[i32] = if z.abs() <= 1 {
        &[-1, 0]
    } else if lz == 0 {
        &[pz - 1, pz]
    } else if lz == 9 {
        &[pz, pz + 1]
    } else {
        &[pz]
    };
    let mut h = i32::MAX;
    for &tx in xs {
        for &tz in zs {
            h = h.min(tile_h(tx, tz));
        }
    }
    h
}

/// The top of a rock outcrop at a cell, if the cell is rock: the north rim, rising from the terraces to cliffs, with a
/// few tall spires.
fn rock_top(x: i32, z: i32) -> Option<i32> {
    let d = dist(x, z) / R_ISLAND;
    let b = north(z);
    let score = d + 0.10 * (vnoise(x as f64 / 30.0, z as f64 / 30.0, 7) - 0.5);
    let thr = 0.80 + 0.45 * (1.0 - b) * (1.0 - b);
    if score < thr {
        return None;
    }
    let rim = GROUND_Y + (3.0 + 11.0 * b) as i32;
    let t = sstep(thr, thr + 0.17, score);
    let cliff = t * 34.0 * (0.35 + 0.65 * vnoise(x as f64 / 14.0, z as f64 / 14.0, 8));
    let n = vnoise(x as f64 / 40.0, z as f64 / 40.0, 9);
    let spire = 20.0 * sstep(0.72, 0.85, n) * t;
    Some((rim + 2 + (cliff + spire) as i32).min(TOP_Y - 1))
}

fn bottom_for(x: i32, z: i32, top: i32, inside_by: f64) -> i32 {
    crate::garden_underside::bottom(x, z, top, inside_by)
}

/// The column at (`x`, `z`), or `None` for open void.
pub fn column(x: i32, z: i32) -> Option<Column> {
    let er = edge_r(x, z);
    if er > R_ISLAND {
        return None;
    }
    let inside = R_ISLAND - er;
    if let Some(top) = rock_top(x, z) {
        let h = hash(x, z, 10) % 10;
        let surface = Cell::Block(if h < 6 {
            "stone"
        } else if h < 9 {
            "dark_stone"
        } else {
            "cobble"
        });
        return Some(Column {
            zone: Zone::Rock,
            top,
            surface,
            above: Cell::Air,
            bottom: bottom_for(x, z, top, inside),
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
    };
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
    if x.abs() <= 1 || z.abs() <= 1 {
        return Some(mk(Zone::Avenue, Cell::Block("stone_brick"), Cell::Air));
    }
    let (lx, lz) = (x.rem_euclid(10), z.rem_euclid(10));
    if lx == 0 || lx == 9 || lz == 0 || lz == 9 {
        return Some(mk(Zone::Path, Cell::Hook(&GARDEN_TURF), Cell::Air));
    }
    let p = plot_kind(x.div_euclid(10), z.div_euclid(10));
    let (surface, above) = plot_cells(p, lx, lz, hash(x, z, 2));
    Some(mk(plot_zone(p), surface, above))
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

/// What is at (`x`, `y`, `z`).
pub fn cell(x: i32, y: i32, z: i32) -> Cell {
    match column(x, z) {
        Some(c) => cell_in(&c, x, y, z),
        None => Cell::Air,
    }
}

/// `cell` with the column already worked out, so a chunk builder works each column out once, not once per cell.
pub fn cell_in(c: &Column, x: i32, y: i32, z: i32) -> Cell {
    if c.zone == Zone::Plaza && y > c.top {
        if let Some(l) = landmark(x, y - c.top, z) {
            return l;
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
            if matches!(c.zone, Zone::Rock) {
                continue;
            }
            for (dx, dz) in [(1, 0), (0, 1)] {
                if let Some(o) = column(x + dx, z + dz) {
                    if o.zone != Zone::Rock {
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
        assert_eq!(column(0, 0).unwrap().top, GROUND_Y);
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
    fn the_void_is_air() {
        assert_eq!(cell(250, GROUND_Y, 250), Cell::Air);
        assert_eq!(cell(0, GROUND_Y - 80, 0), Cell::Air);
        assert!(is_wild_prop("tall_grass") && !is_wild_prop("plank"));
    }
}
