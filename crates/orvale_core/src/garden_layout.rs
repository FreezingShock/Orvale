//! The Garden's fixed map (Farming Hold; plan of 17 Dec, `docs/game/` and `/mnt/project-files/garden-plan/`).
//!
//! One hand-built map, identical on every install: no seed. This file is a PURE generator. It answers "what is at
//! (x, y, z)" from constants and a fixed hash, so it is deterministic and independent of load order. It does not touch
//! the world, the registry or the worker; the dimension code calls `column` or `cell` and maps the answer to block ids
//! (`Cell::name`). Coordinates are centred on the spawn plaza at the origin. The world border is `BORDER_HALF`.
//!
//! Layout (top view, not to scale):
//!   * Plaza, radius 14: spawn, return Thinway and notice board.
//!   * Four stone avenues along the axes.
//!   * Plots of 8x8 on a 10-block grid (1 block of grass path between plots). The tier of a plot is its distance from
//!     the plaza: Hearth Rows (ready, irrigated, ripe crops), Orchard Terrace, Wildmeadow (raw dirt overgrown with wild
//!     props, the clear-your-own-field zone) and Rare Beds.
//!   * Eight floating satellite islands joined to the main island by plank bridges, each a themed crop pocket.
//!
//! Blocks that do not exist yet are `Hook`s: a named slot with a fallback block that exists today. When the block lands
//! in the registry, `Cell::name` returns it with no change here (the "Add the Garden's missing blocks" work).
use crate::crops::{self, Crop};

/// Half the width of the square world border, in blocks. The layout fits inside it with room to spare.
pub const BORDER_HALF: i32 = 160;
/// The y of the top ground layer everywhere in the Garden.
pub const GROUND_Y: i32 = 64;
/// The middle of the plaza, one above the floor: the return portal's spot. The dimension code conjures the portal here
/// (an effect, not a block) when the player is near. Nothing is ever built within `PORTAL_CLEAR` blocks of it.
pub const RETURN_PORTAL: [i32; 3] = [0, GROUND_Y + 1, 0];
/// Radius kept open around `RETURN_PORTAL`.
pub const PORTAL_CLEAR: i32 = 4;
/// Where the player stands on arrival: just off the portal, on the plaza.
pub const SPAWN: [i32; 3] = [0, GROUND_Y + 1, 3];
/// Below this y the player has fallen into the void; the game puts them back at `SPAWN`.
pub const VOID_RESCUE_Y: i32 = 24;
/// The fixed seed the Garden uses for its generator cache and chunk plan (same on every install).
pub const FIXED_SEED: u64 = 0x6172_6465_6E00_0001;

const R_MAIN: i32 = 104;
const R_PLAZA: i32 = 14;
const SAT_R: i32 = 18;
const SAT_CENTRES: [[i32; 2]; 8] = [
    [130, 0],
    [92, 92],
    [0, 130],
    [-92, 92],
    [-130, 0],
    [-92, -92],
    [0, -130],
    [92, -92],
];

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
    Plaza,
    Avenue,
    /// The 1-block path between plots.
    Path,
    HearthRows,
    OrchardTerrace,
    /// Raw dirt and wild props: clear it, till it, plant it.
    Wildmeadow,
    RareBeds,
    /// One of the eight floating islands (0 to 7).
    Satellite(u8),
    Bridge,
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
    /// The block at `GROUND_Y`.
    pub surface: Cell,
    /// The block at `GROUND_Y + 1` (a crop, a bush, a prop), or air.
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

fn plot_kind(px: i32, pz: i32) -> Plot {
    let r2 = d2(px * 10 + 5, pz * 10 + 5);
    if r2 <= 44 * 44 {
        Plot::Ready(Crop::ALL[(hash(px, pz, 1) % Crop::ALL.len() as u64) as usize])
    } else if r2 <= 66 * 66 {
        Plot::Orchard
    } else if r2 <= 88 * 88 {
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
        Plot::Ready(c) => (Cell::Block("wet_tilled_dirt"), Cell::Crop(c, crops::RIPE)),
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
            let roll = h % 100;
            let above = match roll {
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

fn satellite_plot(i: usize) -> Plot {
    [
        Plot::Ready(Crop::Wheat),
        Plot::Ready(Crop::Barley),
        Plot::Ready(Crop::Carrot),
        Plot::Ready(Crop::Potato),
        Plot::Orchard,
        Plot::Orchard,
        Plot::Rare,
        Plot::Rare,
    ][i]
}

fn bottom_for(depth_from_edge: i32) -> i32 {
    GROUND_Y - 4 - (depth_from_edge / 3).clamp(0, 24)
}

/// The column at (`x`, `z`), or `None` for open void.
pub fn column(x: i32, z: i32) -> Option<Column> {
    let r2 = d2(x, z);
    let main = r2 <= R_MAIN * R_MAIN;
    if main {
        let edge = R_MAIN - (r2 as f64).sqrt() as i32;
        return Some(main_column(x, z, r2, bottom_for(edge)));
    }
    for (i, c) in SAT_CENTRES.iter().enumerate() {
        let (dx, dz) = (x - c[0], z - c[1]);
        if d2(dx, dz) <= SAT_R * SAT_R {
            let edge = SAT_R - ((d2(dx, dz)) as f64).sqrt() as i32;
            return Some(satellite_column(i, dx, dz, bottom_for(edge * 2)));
        }
        // Bridge: a 3-wide plank strip along the line from the main island to the satellite.
        let len = ((d2(c[0], c[1])) as f64).sqrt();
        let (ux, uz) = (c[0] as f64 / len, c[1] as f64 / len);
        let t = x as f64 * ux + z as f64 * uz;
        let perp = (x as f64 * uz - z as f64 * ux).abs();
        if perp <= 1.5 && t >= (R_MAIN - 3) as f64 && t <= len - SAT_R as f64 + 3.0 {
            return Some(Column {
                zone: Zone::Bridge,
                surface: Cell::Hook(&PLANK_BRIDGE),
                above: if perp > 1.0 && ((t as i32) % 4 == 0) {
                    Cell::Block("plank_fence")
                } else {
                    Cell::Air
                },
                bottom: GROUND_Y,
            });
        }
    }
    None
}

fn main_column(x: i32, z: i32, r2: i32, bottom: i32) -> Column {
    let mk = |zone, surface, above| Column {
        zone,
        surface,
        above,
        bottom,
    };
    if r2 <= R_PLAZA * R_PLAZA {
        let ring = r2 >= 13 * 13;
        let (surface, above) = if x == 0 && z == 0 {
            (Cell::Block("marble"), Cell::Air)
        } else if ring && (x + z) % 3 == 0 {
            (Cell::Hook(&TERRACE_STONE), Cell::Block("lantern"))
        } else {
            (Cell::Hook(&TERRACE_STONE), Cell::Air)
        };
        return mk(Zone::Plaza, surface, above);
    }
    if x.abs() <= 1 || z.abs() <= 1 {
        return mk(Zone::Avenue, Cell::Block("stone_brick"), Cell::Air);
    }
    let (lx, lz) = (x.rem_euclid(10), z.rem_euclid(10));
    if lx == 0 || lx == 9 || lz == 0 || lz == 9 {
        return mk(Zone::Path, Cell::Hook(&GARDEN_TURF), Cell::Air);
    }
    let p = plot_kind(x.div_euclid(10), z.div_euclid(10));
    let (surface, above) = plot_cells(p, lx, lz, hash(x, z, 2));
    mk(plot_zone(p), surface, above)
}

fn satellite_column(i: usize, dx: i32, dz: i32, bottom: i32) -> Column {
    let mk = |surface, above| Column {
        zone: Zone::Satellite(i as u8),
        surface,
        above,
        bottom,
    };
    // The pocket is the 8x8 plot at dx, dz in -4..=3; local cell 1..=8.
    if (-4..=3).contains(&dx) && (-4..=3).contains(&dz) {
        let (s, a) = plot_cells(
            satellite_plot(i),
            dx + 5,
            dz + 5,
            hash(dx + i as i32 * 977, dz, 3),
        );
        return mk(s, a);
    }
    let h = hash(dx + i as i32 * 977, dz, 4);
    let ring = d2(dx, dz) >= 15 * 15;
    let above = if ring && h % 3 == 0 {
        Cell::Hook(&HEDGE)
    } else if h % 11 == 0 {
        Cell::Block("sunflower")
    } else if h % 17 == 0 {
        Cell::Hook(&SCARECROW)
    } else {
        Cell::Air
    };
    mk(Cell::Hook(&GARDEN_TURF), above)
}

/// The plaza's one landmark, built above the floor (`dy` = blocks above the ground layer): the notice board at x = 8
/// (two posts and a board). The return portal is a conjured effect at `RETURN_PORTAL`, not a block.
fn landmark(x: i32, dy: i32, z: i32) -> Option<Cell> {
    if x == 8 && (-1..=1).contains(&z) {
        return match (z, dy) {
            (-1 | 1, 1..=2) => Some(Cell::Block("plank_fence")),
            (_, 3) => Some(Cell::Hook(&NOTICE_BOARD)),
            _ => None,
        };
    }
    None
}

/// What is at (`x`, `y`, `z`).
pub fn cell(x: i32, y: i32, z: i32) -> Cell {
    let Some(c) = column(x, z) else {
        return Cell::Air;
    };
    if c.zone == Zone::Plaza && y > GROUND_Y {
        if let Some(l) = landmark(x, y - GROUND_Y, z) {
            return l;
        }
    }
    if y > GROUND_Y + 1 || y < c.bottom {
        return Cell::Air;
    }
    match y {
        y if y == GROUND_Y + 1 => c.above,
        y if y == GROUND_Y => c.surface,
        y if y >= GROUND_Y - 3 => Cell::Hook(&GARDEN_SOIL),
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
        for (x, z) in [(3, 7), (-45, 60), (130, 4), (-91, 92)] {
            assert_eq!(column(x, z), column(x, z));
        }
        assert_eq!(hash(5, 9, 2), hash(5, 9, 2));
    }

    #[test]
    fn spawn_is_clear_ground_in_the_plaza() {
        assert_eq!(zone_at(0, 0), Zone::Plaza);
        assert_eq!(cell(0, GROUND_Y, 0), Cell::Block("marble"));
        assert_eq!(cell(SPAWN[0], SPAWN[1], SPAWN[2]), Cell::Air);
        assert_eq!(cell(SPAWN[0], SPAWN[1] + 1, SPAWN[2]), Cell::Air);
    }

    #[test]
    fn everything_fits_inside_the_border() {
        let mut n = 0;
        for x in -BORDER_HALF..=BORDER_HALF {
            for z in [-BORDER_HALF, BORDER_HALF] {
                assert!(column(x, z).is_none() && column(z, x).is_none());
            }
        }
        for (x, z, _) in all_columns() {
            assert!(x.abs() < BORDER_HALF - 8 && z.abs() < BORDER_HALF - 8);
            n += 1;
        }
        assert!(n > 30_000, "{n} columns");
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
        assert!(cells > 1000);
        let share = props as f64 / cells as f64;
        assert!((0.3..0.6).contains(&share), "{share}");
    }

    #[test]
    fn every_tier_and_satellite_exists() {
        let zones: Vec<Zone> = all_columns().into_iter().map(|c| c.2.zone).collect();
        for z in [
            Zone::Plaza,
            Zone::Avenue,
            Zone::Path,
            Zone::HearthRows,
            Zone::OrchardTerrace,
            Zone::Wildmeadow,
            Zone::RareBeds,
            Zone::Bridge,
        ] {
            assert!(zones.contains(&z), "{z:?}");
        }
        for i in 0..8 {
            assert!(zones.contains(&Zone::Satellite(i)), "satellite {i}");
        }
    }

    #[test]
    fn bridges_join_each_satellite_to_the_main_island() {
        for c in SAT_CENTRES {
            let len = (d2(c[0], c[1]) as f64).sqrt();
            let (ux, uz) = (c[0] as f64 / len, c[1] as f64 / len);
            // Walk the centre line from the main edge to the satellite edge: every step has ground.
            let mut t = (R_MAIN - 4) as f64;
            while t <= len - SAT_R as f64 + 2.0 {
                let (x, z) = ((ux * t).round() as i32, (uz * t).round() as i32);
                assert!(column(x, z).is_some(), "gap at {x},{z} toward {c:?}");
                t += 1.0;
            }
        }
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
        for (x, z, c) in all_columns().into_iter().step_by(7) {
            for y in [c.bottom, GROUND_Y - 2, GROUND_Y, GROUND_Y + 1] {
                if let Some(n) = cell(x, y, z).name(&has) {
                    assert!(has(n), "{n} at {x},{y},{z}");
                }
            }
        }
    }

    #[test]
    fn plaza_landmarks_are_structures_not_lone_blocks() {
        // The return portal's spot stays open: nothing within PORTAL_CLEAR, and the spawn is beside it, not on it.
        for dx in -PORTAL_CLEAR..=PORTAL_CLEAR {
            for dz in -PORTAL_CLEAR..=PORTAL_CLEAR {
                for dy in 1..=5 {
                    assert_eq!(cell(dx, GROUND_Y + dy, dz), Cell::Air);
                }
            }
        }
        assert_eq!(zone_at(SPAWN[0], SPAWN[2]), Zone::Plaza);
        assert_ne!([SPAWN[0], SPAWN[2]], [RETURN_PORTAL[0], RETURN_PORTAL[2]]);
        // The notice board: posts with the board across them.
        assert_eq!(cell(8, GROUND_Y + 2, 1), Cell::Block("plank_fence"));
        assert_eq!(cell(8, GROUND_Y + 3, 0), Cell::Hook(&NOTICE_BOARD));
        assert_eq!(cell(8, GROUND_Y + 1, 0), Cell::Air);
    }

    #[test]
    fn the_void_is_air() {
        assert_eq!(cell(150, GROUND_Y, 150), Cell::Air);
        assert_eq!(cell(0, GROUND_Y - 80, 0), Cell::Air);
        assert!(is_wild_prop("tall_grass") && !is_wild_prop("plank"));
    }
}
