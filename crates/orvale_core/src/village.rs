//! The spawn village: the content of the landmark at the origin. A stone disc with a fountain,
//! nine buildings of five kinds (cottages, a tavern, a smithy, a chapel with a spire, a barn, a farmhouse and
//! a miller's house), a market, three wheat fields, an orchard, a pasture with haystacks, a pond, tapering
//! roads that run out to the fields, lanterns along the roads, fences and hedges.
//!
//! Every block is a pure function of its offset from spawn and the seed, so a chunk draws only its own
//! part and never reads a neighbour. Coordinates: `dx` east, `dz` south, `dy` up from the plaza ground,
//! where `dy` 0 is the top block of the ground. Blocks only: props are block-sized until the engine has
//! a fine-voxel layer (see docs/engine/ENGINE_NOTES.md).
//!
//! This is Orvale content: the spawn plaza that the engine gives its ground. The engine receives it through
//! `terrane_core::content::SpawnContent` (`WorldPlan::with_spawn`), so the engine never names it (docs/game/GAME.md).
mod detail;
mod plaza;
mod pots;
mod ring;
use crate::models::lantern_id;
use crate::village_layout::{self as layout, FarmKind, Rect, FARMS, HAY, ROADS, SLOTS};
use terrane_core::block::BlockId;
use terrane_core::{
    block::Block as B,
    content::SpawnContent,
    model::{Attach, Dir},
    noise::{fbm, rand},
    salt,
    terrain::Biome,
};

/// The spawn plaza's content, for `WorldPlan::with_spawn`.
pub static SPAWN: Spawn = Spawn;

/// The village as the spawn plaza's `SpawnContent`. It forwards to the free functions below.
pub struct Spawn;

impl SpawnContent for Spawn {
    fn height(&self) -> i32 {
        HEIGHT
    }
    fn palette(&self) -> terrane_core::content::Palette {
        crate::ids::terrain_palette()
    }
    fn block(&self, dx: i32, dy: i32, dz: i32, seed: u64) -> Option<B> {
        block(dx, dy, dz, seed)
    }
    fn state_block(&self, dx: i32, dy: i32, dz: i32, seed: u64) -> Option<BlockId> {
        state_block(dx, dy, dz, seed)
    }
    fn reach(&self) -> f32 {
        REACH
    }
    fn surface(&self, dx: i32, dz: i32, seed: u64) -> Option<B> {
        surface(dx, dz, seed)
    }
    fn surface_in(&self, biome: Biome, dx: i32, dz: i32, seed: u64) -> Option<B> {
        // Themed ground goes here, one arm per biome. Biomes without an entry in `VERGE` keep the plain village.
        let plain = surface(dx, dz, seed)?;
        match (plain, verge_for(biome)) {
            (B::WornGrass, Some(verge)) => Some(verge),
            _ => Some(plain),
        }
    }
    fn approaches(&self, seed: u64, bearings: &[f32]) {
        set_approaches(seed, bearings);
    }
    fn source(&self) -> &'static str {
        // The button pad's paving and plinths are generated here too, so its layout is part of the hash.
        concat!(
            include_str!("village.rs"),
            include_str!("village/detail.rs"),
            include_str!("village/ring.rs"),
            include_str!("building_kit/gable.rs"),
            include_str!("building_kit/parts.rs"),
            include_str!("village_layout.rs"),
            include_str!("village_farm.rs"),
            include_str!("buttons/layout.rs")
        )
    }
}

/// How far from the centre the village places blocks: past the landmark's 40 blocks, for the meadow ring and the
/// canopies of its trees.
const REACH: f32 = 58.0;

/// Radius of the stone disc around the cairn. Past it, paths and grass take over.
const DISC: f32 = 13.0;
/// Where a house path meets the outer edge of the disc.
const DISC_EDGE: f32 = 14.0;
/// Half the width of a road where it leaves the disc, and where it reaches its far end. Roads taper between them.
const ROAD_HALF_NEAR: f32 = 1.2;
const ROAD_HALF_FAR: f32 = 0.75;
/// The highest block above the plaza ground. Nothing is drawn above it (checked by a test).
/// The chapel's spire is the tallest: its wall (6) plus 15.
pub const HEIGHT: i32 = 26;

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
    /// A bell tower outside the back corner, with a dark spire on top.
    tower: bool,
    /// A steep roof: two blocks of rise for each block in from the eaves, stepped and solid, instead of one.
    steep: bool,
    /// Quarter turns that point the door at the plaza.
    rot: i32,
    /// Stone path to the door (true) or a dirt path (false).
    stone_path: bool,
}

/// A footprint side: the size a template wants, held to the lot the layout gives it (`village_layout::SLOTS`), so a
/// house grows as its lot does and never reaches past it.
const fn fit(want: i32, slot: i32) -> i32 {
    if want < slot {
        want
    } else {
        slot
    }
}

/// The nine buildings. Placement is hand-set so they read as a loose village, not a grid.
const HOUSES: [House; 9] = [
    // Tavern: two storeys, slate-red tile gable, warm windows. Door to the east.
    House {
        cx: SLOTS[0].cx,
        cz: SLOTS[0].cz,
        w: fit(13, SLOTS[0].w),
        steep: false,
        d: fit(9, SLOTS[0].d),
        wall: 7,
        walls: B::Plank,
        roof: B::Tile,
        gable: true,
        floor: B::Plank,
        lit: true,
        two: true,
        smithy: false,
        tower: false,
        rot: SLOTS[0].rot,
        stone_path: true,
    },
    // Smithy: stone walls, open front, hearth and chimney. Door to the south.
    House {
        cx: SLOTS[1].cx,
        cz: SLOTS[1].cz,
        w: fit(9, SLOTS[1].w),
        steep: false,
        d: fit(8, SLOTS[1].d),
        wall: 5,
        walls: B::Stone,
        roof: B::DarkStone,
        gable: true,
        floor: B::Cobble,
        lit: false,
        two: false,
        smithy: true,
        tower: false,
        rot: SLOTS[1].rot,
        stone_path: true,
    },
    // Chapel: marble walls, a dark hipped roof and a bell tower with a spire. Door to the west.
    House {
        cx: SLOTS[2].cx,
        cz: SLOTS[2].cz,
        w: fit(9, SLOTS[2].w),
        steep: false,
        d: fit(13, SLOTS[2].d),
        wall: 8,
        walls: B::Marble,
        roof: B::DarkStone,
        gable: false,
        floor: B::Plank,
        lit: true,
        two: false,
        smithy: false,
        tower: true,
        rot: SLOTS[2].rot,
        stone_path: true,
    },
    // Plaster cottage: white walls, thatch gable. Door to the north.
    House {
        cx: SLOTS[3].cx,
        cz: SLOTS[3].cz,
        w: fit(7, SLOTS[3].w),
        steep: false,
        d: fit(8, SLOTS[3].d),
        wall: 4,
        walls: B::Birch,
        roof: B::Thatch,
        gable: true,
        floor: B::Plank,
        lit: true,
        two: false,
        smithy: false,
        tower: false,
        rot: SLOTS[3].rot,
        stone_path: false,
    },
    // Timber cottage: plank walls, tile hip. Door to the north.
    House {
        cx: SLOTS[4].cx,
        cz: SLOTS[4].cz,
        w: fit(8, SLOTS[4].w),
        steep: false,
        d: fit(7, SLOTS[4].d),
        wall: 4,
        walls: B::Plank,
        roof: B::Tile,
        gable: false,
        floor: B::Plank,
        lit: true,
        two: false,
        smithy: false,
        tower: false,
        rot: SLOTS[4].rot,
        stone_path: false,
    },
    // Small cottage: white walls, tile gable, dark windows. Door to the east.
    House {
        cx: SLOTS[5].cx,
        cz: SLOTS[5].cz,
        w: fit(6, SLOTS[5].w),
        steep: false,
        d: fit(6, SLOTS[5].d),
        wall: 4,
        walls: B::Birch,
        roof: B::Tile,
        gable: true,
        floor: B::Plank,
        lit: false,
        two: false,
        smithy: false,
        tower: false,
        rot: SLOTS[5].rot,
        stone_path: false,
    },
    // Barn: tall plank walls, thatch gable, dark windows. Door to the west.
    House {
        cx: SLOTS[6].cx,
        cz: SLOTS[6].cz,
        w: fit(10, SLOTS[6].w),
        steep: false,
        d: fit(8, SLOTS[6].d),
        wall: 6,
        walls: B::Plank,
        roof: B::Thatch,
        gable: true,
        floor: B::Plank,
        lit: false,
        two: false,
        smithy: false,
        tower: false,
        rot: SLOTS[6].rot,
        stone_path: false,
    },
    // Farmhouse: plank walls, thatch gable, lit windows. Door to the east, toward the plaza.
    House {
        cx: SLOTS[7].cx,
        cz: SLOTS[7].cz,
        w: fit(7, SLOTS[7].w),
        steep: false,
        d: fit(7, SLOTS[7].d),
        wall: 4,
        walls: B::Plank,
        roof: B::Thatch,
        gable: true,
        floor: B::Plank,
        lit: true,
        two: false,
        smithy: false,
        tower: false,
        rot: SLOTS[7].rot,
        stone_path: false,
    },
    // Miller's house: birch walls, a tile hip, dark windows. Door to the west, toward the plaza.
    House {
        cx: SLOTS[8].cx,
        cz: SLOTS[8].cz,
        w: fit(7, SLOTS[8].w),
        steep: false,
        d: fit(7, SLOTS[8].d),
        wall: 5,
        walls: B::Birch,
        roof: B::Tile,
        gable: false,
        floor: B::Plank,
        lit: false,
        two: false,
        smithy: false,
        tower: false,
        rot: SLOTS[8].rot,
        stone_path: false,
    },
];

/// Lampposts: a post of four fences with a fence arm at the top that reaches toward the plaza, and a lantern hanging
/// from the arm (`lamppost_fence`, `lamppost_lantern`). Some stand along the roads.
const LANTERNS: [(i32, i32); 8] = [
    // The plaza and its gardens light themselves with lanterns on their walls and wall posts (`plaza`).
    // Along each avenue, one either side, past the arch.
    (29, 2),
    (32, -2),
    (-29, -2),
    (-32, 2),
    (2, 29),
    (-2, 32),
    (-2, -29),
    (2, -32),
];
/// Where the village's lone trees stand for `seed`: a jittered grid of candidate spots across the open ground, kept only
/// where nothing is built (`tree_ok`) and thinned by how wooded the spawn biome is, so a village in a bare steppe stays
/// bare and one in a forest stands among trees. Pure in the seed, so it never depends on load order.
fn tree_spots(seed: u64) -> Vec<(i32, i32)> {
    let biome = terrane_core::terrain::spawn_biome(seed);
    let density = match biome {
        Biome::Forest
        | Biome::PineForest
        | Biome::MapleSpruce
        | Biome::OldGrowth
        | Biome::Cherry => 0.7,
        Biome::Meadow | Biome::Autumn | Biome::Marsh => 0.5,
        Biome::Snow => 0.4,
        _ => 0.15,
    };
    let mut out = Vec::new();
    for i in -9..=9 {
        for j in -9..=9 {
            let x = i * 6 + (rand(seed ^ salt::TREE_SPECIES, i, j + 500) * 5.0) as i32 - 2;
            let z = j * 6 + (rand(seed ^ salt::TREE_SPECIES, i + 500, j) * 5.0) as i32 - 2;
            let r2 = x * x + z * z;
            // Past the houses (the meadow ring) they stand thinner, and never by a road out.
            let outer = r2 > 37 * 37;
            if (24 * 24..=50 * 50).contains(&r2)
                && tree_ok(x, z)
                && !(outer && ring::on_a_road(x, z, seed, 6.0))
                && rand(seed ^ salt::TREE_SUBSEED, x, z) < density * if outer { 0.45 } else { 1.0 }
            {
                out.push((x, z));
            }
        }
    }
    out
}
/// Bushes: 2 by 2 cushions of light leaves a block high, with one leaf on top of the north-west corner. Each
/// is named by that corner. They fill the gaps by the cottages and the tavern.
const BUSHES: [(i32, i32); 0] = [];
/// Flower beds, inclusive rectangles at dy 1: x0, x1, z0, z1. Both sit in open grass for every seed checked
/// (0 to 39): the old spots, (12, 13, 13, 15) and (-18, -16, 13, 14), lay across a winding road (7 Dec 2026).
const FLOWER_BEDS: [(i32, i32, i32, i32); 0] = [];
/// Low fences, from one end to the other, axis-aligned.
const FENCES: [((i32, i32), (i32, i32)); 0] = [];

// ---- Where the world's trails arrive ----
// The plan tells the village, once per seed and before any block is asked for (`SpawnContent::approaches`), at which
// bearings trails cross a circle of `APPROACH_RADIUS` blocks. The village lays a cobbled road from the ring out to
// each one, with a gate of two timber posts, so the outward road meets the village in a place built for it.

/// Per seed, the bearings (radians) of the arriving trails.
static APPROACHES: std::sync::RwLock<Vec<(u64, std::sync::Arc<Vec<f32>>)>> =
    std::sync::RwLock::new(Vec::new());

fn set_approaches(seed: u64, bearings: &[f32]) {
    let mut all = APPROACHES.write().unwrap();
    all.retain(|(s, _)| *s != seed);
    // A few seeds at a time (the world and the title screen's) is all that is ever live.
    if all.len() >= 8 {
        all.remove(0);
    }
    all.push((seed, std::sync::Arc::new(bearings.to_vec())));
}

thread_local! {
    static LAST_APPROACHES: std::cell::RefCell<Option<(u64, std::sync::Arc<Vec<f32>>)>> =
        const { std::cell::RefCell::new(None) };
}

/// The arriving trails' bearings for `seed`, or none when the plan has not said (a world with no trails, or tools
/// that build the village without a plan). Cached per thread, so a column costs no lock.
fn approaches(seed: u64) -> std::sync::Arc<Vec<f32>> {
    LAST_APPROACHES.with(|c| {
        if let Some((s, a)) = &*c.borrow() {
            if *s == seed {
                return a.clone();
            }
        }
        let found = APPROACHES
            .read()
            .unwrap()
            .iter()
            .find(|(s, _)| *s == seed)
            .map(|(_, a)| a.clone())
            .unwrap_or_default();
        // Only remember a real answer: an empty one may just be "not told yet".
        if !found.is_empty() {
            *c.borrow_mut() = Some((seed, found.clone()));
        }
        found
    })
}

/// Road from the ring out past the gate to where the trail takes over, along bearing `a`.
const GATE_R: f32 = 35.0;
const GATE_ROAD_END: f32 = 41.0;

/// The archways: one over each avenue, `ARCH_AT` blocks from the cairn, just outside the ring road. Two marble piers
/// either side of the marble, five high, a lintel across them, a cap over the middle and a lantern on top. They stand
/// on the cobble trim, so the way between them is the avenue's full marble width.
fn arch(dx: i32, dy: i32, dz: i32) -> Option<B> {
    if !(1..=8).contains(&dy) {
        return None;
    }
    let (t, s) = if dx.abs() == layout::ARCH_AT && dz.abs() <= layout::AVENUE_TRIM {
        (dx.abs(), dz)
    } else if dz.abs() == layout::ARCH_AT && dx.abs() <= layout::AVENUE_TRIM {
        (dz.abs(), dx)
    } else {
        return None;
    };
    debug_assert_eq!(t, layout::ARCH_AT);
    let pier = s.abs() == layout::AVENUE_TRIM;
    match dy {
        1..=5 if pier => Some(B::Stone),
        6 => Some(B::Stone),
        7 if s.abs() <= 1 => Some(B::Stone),
        8 if s == 0 => Some(B::Lantern),
        _ => None,
    }
}

/// The full-detail stone of the avenues and their archways: a stone brick spine with polished andesite either side, some
/// mossy brick in the trim, brick piers and lintel, a polished cap, stair corbels under the lintel and a lantern hung
/// on a chain over the middle of the way. The plain blocks (`ground`, `arch`) carry the same shapes in stone.
fn avenue_state(dx: i32, dy: i32, dz: i32, seed: u64) -> Option<BlockId> {
    use crate::stairs::{stair_id, Half, Stair};
    let id = |n: &str| crate::blocks::REGISTRY.id_of(n).expect("avenue block");
    let roll = rand(seed ^ salt::VILLAGE_ROCK, dx * 5 + dy * 3, dz * 7 - dy);
    let brick = || {
        if roll < 0.25 {
            id("mossy_stone_brick")
        } else {
            id("stone_brick")
        }
    };
    if dy == 0 {
        let (_, across) = layout::avenue(dx, dz, layout::AVENUE_TRIM)?;
        return match across.abs() {
            0 => Some(id("stone_brick")),
            1 => Some(id("polished_andesite")),
            _ => (roll < 0.2).then(|| id("mossy_stone_brick")),
        };
    }
    let (t, s, along_x) = if dx.abs() == layout::ARCH_AT && dz.abs() <= layout::AVENUE_TRIM {
        (dx.abs(), dz, true)
    } else if dz.abs() == layout::ARCH_AT && dx.abs() <= layout::AVENUE_TRIM {
        (dz.abs(), dx, false)
    } else {
        return None;
    };
    debug_assert_eq!(t, layout::ARCH_AT);
    match dy {
        1..=6 if arch(dx, dy, dz).is_some() => Some(brick()),
        7 if s.abs() <= 1 => Some(id("polished_andesite")),
        5 if s.abs() == 1 => {
            // The step sits against the pier: the stair's back (opposite its facing) points at the pier.
            let facing = match (along_x, s > 0) {
                (true, true) => Dir::North,
                (true, false) => Dir::South,
                (false, true) => Dir::West,
                (false, false) => Dir::East,
            };
            Some(stair_id(
                crate::blocks::STAIR_BASES
                    .iter()
                    .position(|&n| n == "stone_brick")
                    .expect("stone brick stair"),
                Stair {
                    facing,
                    half: Half::Top,
                },
            ))
        }
        5 if s == 0 => Some(id("chain")),
        4 if s == 0 => Some(lantern_id(Attach::Ceiling)),
        _ => None,
    }
}

/// The gate's two posts and their lanterns: timber posts three high either side of the road at `GATE_R` (35 blocks, where the avenue ends).
fn gate_post(dx: i32, dy: i32, dz: i32, seed: u64) -> Option<B> {
    let r2 = (dx * dx + dz * dz) as f32;
    if !(1..=4).contains(&dy) || !(32.0 * 32.0..39.0 * 39.0).contains(&r2) {
        return None;
    }
    let mut hit = None;
    for_exits(seed, |a| {
        let (c, s) = (a.cos(), a.sin());
        for side in [-2.6f32, 2.6] {
            let (px, pz) = (GATE_R * c - side * s, GATE_R * s + side * c);
            if (px.round() as i32, pz.round() as i32) == (dx, dz) {
                // A stone cap under the lantern: a floor lantern never stands on a log (test `no_lantern_sits_on_top_of_a_log`).
                hit = Some(match dy {
                    4 => B::Lantern,
                    3 => B::Stone,
                    _ => B::Trunk,
                });
            }
        }
    });
    hit
}

/// Calls `f` with the bearing of every way out of the village: the four marked exits (`FIXED_EXITS`) that always
/// exist, minus any a world trail arrives beside, plus each arriving trail's own bearing.
fn for_exits(seed: u64, mut f: impl FnMut(f32)) {
    let trails = approaches(seed);
    for &fixed in layout::FIXED_EXITS.iter() {
        let near = |a: f32| {
            let d = (a - fixed).rem_euclid(std::f32::consts::TAU);
            d.min(std::f32::consts::TAU - d) < layout::EXIT_MERGE
        };
        if !trails.iter().any(|&a| near(a)) {
            f(fixed);
        }
    }
    for &a in trails.iter() {
        f(a);
    }
}

/// Whether (dx, dz) is one of the two cells straight out from a crop plot's gate: a villager has to walk through them.
fn in_front_of_a_gate(dx: i32, dz: i32) -> bool {
    FARMS.iter().filter(|f| f.is_crop()).any(|f| {
        let out = if f.gate.0 < f.rect.x0 { -1 } else { 1 };
        dz == f.gate.1 && (1..=2).any(|k| dx == f.gate.0 + out * k)
    })
}

/// How far south the avenue's mouth reaches past the pad's last row.
const PAD_MOUTH_Z: i32 = 7;

/// The ring road: its radius from the cairn (outside the disc, in front of every door) and its half width.
const RING_R: f32 = 21.5;
const RING_HALF: f32 = 1.2;
/// The block that tops the spawn plaza's flat ground at a column, or None where the plaza leaves it alone.
/// `dx` and `dz` are offsets from spawn. The landmark pass and the column top both use this, so the paving
/// shows at every level of detail: the coarse levels never sample the ground layer (`dy` 0) on their own.
pub fn surface(dx: i32, dz: i32, seed: u64) -> Option<B> {
    ground(dx, 0, dz, seed)
}

/// The trodden verge beside a village road (`WornGrass`), per spawn biome. The grass verge is green, so on a
/// biome whose ground is not green it reads as a stripe. A biome listed here swaps that verge for its own ground.
/// Only snow is set so far (Nathan to pick the rest from the palette sheet in `docs/game/VILLAGE_PALETTE.md`).
const VERGE: [(Biome, B); 2] = [(Biome::Snow, B::Snow), (Biome::Desert, B::Sand)];

/// Building and road materials per spawn biome. Each row remaps the blocks the village is authored in
/// (`from`, the plain timber village) to what that biome builds with (`to`). A block not listed stays. Timber
/// frames (`Trunk`), glass and lanterns are never remapped, so every village keeps its windows and posts.
/// Biomes without a row (Meadow, Forest, Autumn, Beach, Ocean) keep the plain village.
/// New blocks (coarse dirt, granite, andesite, slate...) are one-line drops: change a `to` in this table.
struct Theme {
    biome: Biome,
    /// Pairs of (authored block, block used in this biome).
    map: &'static [(B, B)],
}

const THEMES: [Theme; 5] = [
    // Desert: sand-coloured plaster walls and thatch roofs on timber; no red tile, nothing green.
    Theme {
        biome: Biome::Desert,
        map: &[
            (B::Birch, B::Sand),
            (B::Tile, B::Thatch),
            (B::Cobble, B::Sand),
        ],
    },
    // Snow and highland: stone walls, dark slate roofs, timber kept for frames.
    Theme {
        biome: Biome::Snow,
        map: &[
            (B::Birch, B::Stone),
            (B::Plank, B::Stone),
            (B::Tile, B::DarkStone),
            (B::Thatch, B::DarkStone),
        ],
    },
    Theme {
        biome: Biome::Highland,
        map: &[
            (B::Birch, B::Stone),
            (B::Tile, B::DarkStone),
            (B::Thatch, B::DarkStone),
        ],
    },
    // Steppe: thatch and plank, no red tile.
    Theme {
        biome: Biome::Steppe,
        map: &[(B::Tile, B::Thatch), (B::Birch, B::Plank)],
    },
    // Pine forest: dark roofs, timber walls.
    Theme {
        biome: Biome::PineForest,
        map: &[(B::Tile, B::DarkStone), (B::Birch, B::Plank)],
    },
];

/// The village's broadleaf foliage for `seed`: the base leaf and a shade, the same two blocks the world's own broadleaf
/// trees use in the spawn biome, so a hedge, a planter or a bush matches the trees and the grass beside it.
fn leaves(seed: u64) -> [B; 2] {
    let biome = terrane_core::terrain::spawn_biome(seed);
    village_species(biome).leaves(biome)
}

/// The tree whose leaves the village's hedges, bushes and orchard wear: the one the land round it grows, so the village
/// shares its biome's leaf colour (leaves and ground grass share one colour per biome). Spruce where the land is
/// conifer, a blossom bush in the cherry hills, oak elsewhere.
fn village_species(biome: Biome) -> terrane_core::tree::Species {
    use terrane_core::tree::Species;
    match biome {
        Biome::Snow | Biome::PineForest | Biome::OldGrowth | Biome::Marsh | Biome::MapleSpruce => {
            Species::Spruce
        }
        Biome::Cherry => Species::Bush,
        _ => Species::Oak,
    }
}

/// A leaf block of the village's foliage: the shade on `shade` of the cells, the base on the rest.
fn leaf_of(seed: u64, dx: i32, dz: i32, shade: f32) -> B {
    let [base, light] = leaves(seed);
    if rand(seed ^ salt::VILLAGE_ROCK, dx, dz) < shade {
        light
    } else {
        base
    }
}

/// Remaps one authored block for the spawn biome of `seed`.
fn themed(seed: u64, b: B) -> B {
    let biome = terrane_core::terrain::spawn_biome(seed);
    THEMES
        .iter()
        .find(|t| t.biome == biome)
        .and_then(|t| t.map.iter().find(|(from, _)| *from == b))
        .map_or(b, |(_, to)| *to)
}

/// The verge block for `biome`, or None where the village keeps the plain trodden grass.
pub fn verge_for(biome: Biome) -> Option<B> {
    VERGE.iter().find(|(b, _)| *b == biome).map(|(_, v)| *v)
}

/// Where the spawn camera starts: standing on the west spoke just inside the ring road, at eye height, looking up
/// the spoke at the cairn and its lantern, with the plaza's inlay and the houses fanning out on either side. It
/// is a walk-in view, not a drop from the sky: the first sight is the village as someone arriving sees it. The eye stands
/// three blocks off the spoke's axis. Returns the eye
/// position, and the yaw and pitch (radians) that look at the cairn. `at` is the plaza centre, which is the origin on
/// most seeds.
/// The spawn plaza's centre (x, z) for a plan: the origin on most seeds, else the mainland site the plan picked.
pub fn plaza_centre(plan: &terrane_core::plan::WorldPlan) -> [f32; 2] {
    let l = &plan.landmarks[0];
    [l.x as f32, l.z as f32]
}

pub fn spawn_view(at: [f32; 2], ground: f32) -> ([f32; 3], f32, f32) {
    // Standing feet at `ground + 1` (on top of the paving), a 1.62 block eye. `at` is the plaza's centre (x, z).
    let eye = [at[0] - 19.0, ground + 2.62, at[1]];
    let target = [at[0], ground + 6.0, at[1]];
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
    if let Some(b) = arch(dx, dy, dz) {
        return Some(b);
    }
    if let Some(b) = gate_post(dx, dy, dz, seed) {
        return Some(b);
    }
    for h in HOUSES.iter() {
        if let Some(b) = house(h, dx, dy, dz) {
            return Some(themed(seed, b));
        }
    }
    if let Some(b) = lone_tree(dx, dy, dz, seed) {
        return Some(b);
    }
    if let Some(b) = ring::block(dx, dy, dz, seed) {
        return Some(b);
    }
    if let Some(b) = market(dx - MARKET_SHIFT, dy, dz) {
        return Some(b);
    }
    if let Some(b) = field(dx, dy, dz, seed) {
        return Some(b);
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

/// The plaza's fountain, at the centre where the cairn stood. Its stone spire is the cairn's descendant and its
/// lantern on top is still the landmark's marker. From the ground up: a round basin of water in a marble kerb, a
/// pedestal of cairn stone, an upper bowl that holds water too, and a slim spire. Every part is round (a disc of
/// radius r), so it reads as one fountain from every side, and nothing is wider than the old cairn's base.
fn cairn(dx: i32, dy: i32, dz: i32, _seed: u64) -> Option<B> {
    plaza::fountain(dx, dy, dz)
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
        // Stone floors lay in a checker: slate and cobble in the smithy, marble and cobble in the chapel.
        let checker = (lx + lz) % 2 == 0;
        return if !inside {
            None
        } else if h.smithy {
            Some(if checker { B::Cobble } else { B::Stone })
        } else if h.tower {
            Some(if checker { B::Marble } else { B::Cobble })
        } else {
            Some(h.floor)
        };
    }
    // The roof is one block thick, stepping up from the eaves to the ridge.
    let t = if h.gable {
        (lz + 1).min(h.d - lz)
    } else {
        (lx + 1).min(h.w - lx).min(lz + 1).min(h.d - lz)
    };
    let rh = h.wall + 1 + if h.steep { 2 * t } else { t };
    // The smithy's anvil at (2, 2) is a real anvil (`furnishing`).
    if !inside {
        return if dy == rh { Some(h.roof) } else { None };
    }
    if dy <= h.wall {
        if lx == 0 || lx == h.w - 1 || lz == 0 || lz == h.d - 1 {
            return wall(h, lx, lz, dy);
        }
        if h.two && dy == 4 {
            // The stairwell is open over the stair (`loft_stair`).
            return if stairwell(h, lx, lz) {
                None
            } else {
                Some(h.floor)
            };
        }
        if loft_stair(h, lx, lz, dy) {
            return None; // a state block (`furnishing`)
        }
        return interior(h, lx, lz, dy);
    }
    if dy == rh {
        return Some(h.roof);
    }
    // A hip over a square plan ends in one block; a block under it ties it to the ring (it would float).
    if !h.gable
        && !h.steep
        && dy + 1 == rh
        && dy > h.wall
        && lx == h.w / 2
        && lz == h.d / 2
        && h.w == h.d
        && h.w % 2 == 1
    {
        return Some(h.roof);
    }
    // A steep roof is solid under its stepped top, so each step's riser is roof and not a hole. The gable ends
    // keep their wall triangle.
    let gable_end = h.gable && (lx == 0 || lx == h.w - 1);
    if h.steep && dy > h.wall && dy < rh && !gable_end {
        return Some(h.roof);
    }
    if dy < rh && h.gable && (lx == 0 || lx == h.w - 1) {
        // The triangle of a gable end.
        return Some(h.walls);
    }
    None
}

/// What a house is furnished as. Inferred from its build so the nine house literals stay as they are.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Use {
    Tavern,
    Smithy,
    Chapel,
    Barn,
    Cottage,
}

fn use_of(h: &House) -> Use {
    if h.smithy {
        Use::Smithy
    } else if h.tower {
        Use::Chapel
    } else if h.two {
        Use::Tavern
    } else if h.wall >= 6 {
        Use::Barn
    } else {
        Use::Cottage
    }
}

/// Furniture inside a house, at local cell (`lx`, `lz`) (`lz` 0 is the front wall, the door at `w / 2`) and height `dy`
/// (1 up to the wall top, above the floor at 0, and above the upper floor at 4 in a two-storey house). Blocks only
/// until slabs and stairs are placed here (see docs/game/VILLAGE.md); each piece is a plain block so a later pass can
/// swap it for a model. The way in from the door (the column `lx == w / 2`, two cells deep) is always clear.
fn interior(_h: &House, _lx: i32, _lz: i32, _dy: i32) -> Option<B> {
    // All furniture is a state block now (`detail`), so the plain-block layer stays empty.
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
    let window_col = front && window_cols(h).contains(&lx);
    let side_window = !front
        && (lx == 0 || lx == h.w - 1)
        && lz != h.d - 1
        && (lz == h.d / 2 || (h.d >= 9 && (lz - h.d / 2).abs() == 3));
    let back_window = lz == h.d - 1 && h.w >= 7 && !h.tower && (lx == 2 || lx == h.w - 3);
    // A chapel's windows are tall; a two-storey house has a row on each floor.
    let rows = if h.tower { 3..=5 } else { 2..=2 };
    if (window_col || side_window || back_window) && (rows.contains(&dy) || (h.two && dy == 5)) {
        // Glass, set in the timber frame. A lit house is lit by the lanterns on its walls (`house_lantern`).
        return Some(B::Glass);
    }
    Some(h.walls)
}

/// The front-wall columns with windows. Never beside the door: a window keeps at least one wall block between it and
/// the door's column, so no pane stands against a door.
/// Whether `x` is one of `window_cols`, without building the list (the yard props ask this per cell).
fn is_window_col(h: &House, x: i32) -> bool {
    let door = h.w / 2;
    let near = x >= 1 && x <= h.w - 2 && (x - door).abs() >= 2;
    near && (x == 1 || x == h.w - 2 || (h.w >= 9 && (x == door - 3 || x == door + 3)))
}

fn window_cols(h: &House) -> Vec<i32> {
    let door = h.w / 2;
    let mut cols = vec![1, h.w - 2];
    if h.w >= 9 {
        cols.extend([door - 3, door + 3]);
    }
    cols.retain(|&x| x >= 1 && x <= h.w - 2 && (x - door).abs() >= 2);
    cols.sort();
    cols.dedup();
    cols
}

/// The bell tower: a marble shaft, a dark belfry, then a dark spire that narrows to a lantern on its tip.
/// `x` and `z` run 0 to 2. The spire is 6 blocks tall, so the tower tops out at `wall + 15`.
fn tower(wall: i32, dy: i32, x: i32, z: i32) -> Option<B> {
    if dy < 1 {
        return None;
    }
    let edge = x == 0 || x == 2 || z == 0 || z == 2;
    let centre = x == 1 && z == 1;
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
    // Manhattan distance from the tower's centre: 0 at the middle, 1 at the edge middles, 2 at the corners.
    let r = (x - 1).abs() + (z - 1).abs();
    match dy - (wall + 10) {
        0 => (r <= 2).then_some(B::DarkStone),
        1 => (r <= 1).then_some(B::DarkStone),
        2..=4 => centre.then_some(B::DarkStone),
        5 => centre.then_some(B::Lantern),
        _ => None,
    }
}

thread_local! {
    static TREES: std::cell::RefCell<Option<(u64, std::sync::Arc<std::collections::HashMap<(i32, i32, i32), B>>)>> =
        const { std::cell::RefCell::new(None) };
}

/// Every block of the village's trees for `seed`, by offset from spawn. They are grown by the world's own tree
/// generator (`terrane_core::tree`), the species the spawn biome grows, so they look like the forest's trees and carry
/// the biome's leaf colours. Cached per thread: a seed's trees are a pure function of the seed.
fn tree_cells(seed: u64) -> std::sync::Arc<std::collections::HashMap<(i32, i32, i32), B>> {
    TREES.with(|c| {
        if let Some((s, cells)) = &*c.borrow() {
            if *s == seed {
                return cells.clone();
            }
        }
        let biome = terrane_core::terrain::spawn_biome(seed);
        let mut cells = std::collections::HashMap::new();
        for (cx, cz) in tree_spots(seed) {
            let roll = rand(seed ^ salt::TREE_SPECIES, cx, cz);
            let species = terrane_core::tree::choose(biome, 50, roll);
            let tree = terrane_core::tree::Tree {
                leaf_of: None,
                species,
                x: cx,
                base: 0,
                z: cz,
                biome,
                snowy: biome == Biome::Snow,
                seed: seed ^ salt::TREE_SUBSEED,
            };
            terrane_core::tree::grow(&tree, &mut |x, y, z, b| {
                if (1..=HEIGHT).contains(&y) {
                    // Wood overwrites leaves, leaves only fill air, as in the forest.
                    let old = cells.get(&(x, y, z)).copied();
                    if old.is_none() || terrane_core::tree::is_wood(b) {
                        cells.insert((x, y, z), b);
                    }
                }
            });
        }
        let cells = std::sync::Arc::new(cells);
        *c.borrow_mut() = Some((seed, cells.clone()));
        cells
    })
}

/// The lone trees: one grown tree at each of `tree_spots`. Ragged like the forest's own, so a coarse level of
/// detail keeps what it samples of them, not every cell.
/// A lone tree stands only where nothing is built: clear of every lot (with its yard), farm and avenue by a canopy's width, and of the
/// lampposts, so no canopy covers a lantern.
fn tree_ok(x: i32, z: i32) -> bool {
    // Farm corner posts carry lanterns too, so a farm keeps a canopy's width of clear ground round its fence.
    let off_farms = FARMS.iter().all(|f| {
        let q = f.rect;
        x < q.x0 - 6 || x > q.x1 + 6 || z < q.z0 - 6 || z > q.z1 + 6
    });
    // A canopy never hangs over an avenue or the plaza's ring.
    x.abs() >= 7
        && z.abs() >= 7
        && !layout::reserved(x, z, 1)
        && off_farms
        && LANTERNS
            .iter()
            .chain(CORNER_POSTS.iter())
            .all(|&(lx, lz)| (x - lx).abs().max((z - lz).abs()) > 8)
}

pub fn lone_tree(dx: i32, dy: i32, dz: i32, seed: u64) -> Option<B> {
    let reach = 50 + terrane_core::tree::MAX_REACH;
    let near = dx.abs() <= reach && dz.abs() <= reach;
    if !near || dy < 1 {
        return None;
    }
    tree_cells(seed).get(&(dx, dy, dz)).copied()
}

/// The market stall: a pitched awning of striped stairs on four fence posts, a plank counter at the front, bales of
/// hay and a shelf behind it. The solid parts are here; the awning, posts and shelf are state blocks
/// (`market_state`), and a lantern hangs from the ridge (`MARKET_LANTERN`).
fn market(dx: i32, dy: i32, dz: i32) -> Option<B> {
    // The counter, with a plank on top of it at its ends so it reads as a bench, not a wall.
    if (-3..=0).contains(&dx) && dz == 16 && dy == 1 {
        return Some(B::Plank);
    }
    // The ridge beam under the awning's cap.
    if (-5..=2).contains(&dx) && dz == 17 && dy == 4 {
        return Some(B::Plank);
    }
    // Goods: hay bales at the back, on the ground.
    if (dx == -3 || dx == -2) && dz == 18 && dy == 1 {
        return Some(B::Thatch);
    }
    None
}

/// The awning's stair materials, by stripe (an index into `blocks::STAIR_BASES`): plank and birch plank.
const AWNING_STRIPES: [usize; 2] = [0, 1];

/// The stall's state blocks: the stair awning (an eave row of stairs at the first and last of five rows, then a
/// second row stepping up, then the ridge slab), and a fence post at each corner.
fn market_state(dx: i32, dy: i32, dz: i32) -> Option<BlockId> {
    use crate::stairs::{stair_id, Half, Stair};
    if [-4, 1].contains(&dx) && [15, 19].contains(&dz) && (1..=2).contains(&dy) {
        return Some(crate::carpentry::fence_id(0));
    }
    if !(-5..=2).contains(&dx) {
        return None;
    }
    let stripe = AWNING_STRIPES[dx.rem_euclid(2) as usize];
    // A stair's high side is the one away from its facing: the north slope faces north and climbs to the south.
    let stair = |facing| {
        stair_id(
            stripe,
            Stair {
                facing,
                half: Half::Bottom,
            },
        )
    };
    match (dy, dz) {
        (3, 15) | (4, 16) => Some(stair(Dir::North)),
        (3, 19) | (4, 18) => Some(stair(Dir::South)),
        (5, 17) => {
            let plank = crate::blocks::REGISTRY.id_of("plank")?;
            crate::carpentry::slab_id(plank, terrane_core::block::SlabHalf::Bottom)
        }
        _ => None,
    }
}

/// Blocks above the ground in and round the fields: fences and hedges on each ring, crop rows, orchard trees
/// and haystacks. The ground itself (tilled dirt, the pond and its rim) is in `field_ground`.
fn field(dx: i32, dy: i32, dz: i32, seed: u64) -> Option<B> {
    for f in FARMS.iter() {
        if f.kind == FarmKind::Pond {
            continue;
        }
        if f.is_crop() && f.rect.ring(dx, dz) {
            // Crop plots are fenced with state blocks (`crop_ring`).
            continue;
        }
        if f.rect.ring(dx, dz) && dy >= 1 && (dx, dz) != f.gate {
            if f.hedge {
                return if dy <= 2 {
                    Some(leaf_of(seed, dx, dz, 0.4))
                } else {
                    None
                };
            }
            return fence_block(f.rect, dx, dy, dz);
        }
        if f.rect.has(dx, dz) && dy >= 1 {
            match f.kind {
                // Furrows are bare tilled ground for now. Wheat is a crop the player plants on tilled ground (a
                // later feature), never a block the village lays down (Nathan, 7 Dec 2026).
                FarmKind::Wheat | FarmKind::Barley => {}
                FarmKind::Orchard => return orchard(f.rect, dx, dy, dz, seed),
                FarmKind::Pasture => {
                    for &(x0, x1, z0, z1) in HAY.iter() {
                        if (x0..=x1).contains(&dx) && (z0..=z1).contains(&dz) {
                            if dy == 1 {
                                return Some(B::Thatch);
                            }
                            if dy == 2 && (dx, dz) == (x0, z0) {
                                return Some(B::Thatch);
                            }
                        }
                    }
                }
                FarmKind::Pond => {}
            }
        }
    }
    None
}

/// Every sown crop cell of the village's fields, as (x, z) from the plaza centre, in row order (west to east along
/// each row). The village's Growers walk these rows to harvest and resow.
pub fn crop_cells() -> Vec<[i32; 2]> {
    let mut out = Vec::new();
    for f in FARMS.iter().filter(|f| f.is_crop()) {
        for dz in f.rect.z0..=f.rect.z1 {
            for dx in f.rect.x0..=f.rect.x1 {
                // A crop row's ground is wet tilled dirt (a channel is water, the path is left alone).
                if crop_fields(dx, 0, dz, 0) == Some(crate::farming::tilled_for(true)) {
                    out.push([dx, dz]);
                }
            }
        }
    }
    out
}

/// What a crop plot is sown with: intercropping, its crop rows alternating between two different crops. The pair is
/// picked from the seed and the plot's place, so it is random across worlds and plots but stable for each. The plot's
/// kind (wheat or barley) is the first crop, so a village still reads as a grain village; the second is any of the others,
/// carrots and potatoes included.
fn plot_sowing(f: &layout::Farm, seed: u64) -> crate::village_farm::Sowing {
    use crate::crops::Crop;
    let first = if f.kind == FarmKind::Wheat {
        Crop::Wheat
    } else {
        Crop::Barley
    };
    let others: Vec<Crop> = Crop::ALL.iter().copied().filter(|&c| c != first).collect();
    let roll = rand(seed ^ salt::VILLAGE_ROCK, f.rect.x0, f.rect.z0);
    let second = others[((roll * others.len() as f32) as usize).min(others.len() - 1)];
    // Half the plots lead with the second crop, so a carrot or potato row sometimes comes first at the gate end.
    if rand(seed ^ salt::VILLAGE_STONE_EDGE, f.rect.z0, f.rect.x0) < 0.5 {
        crate::village_farm::Sowing::Rows(first, second)
    } else {
        crate::village_farm::Sowing::Rows(second, first)
    }
}

/// The sown fields: tilled rows, water channels and growing crops (`village_farm`). Each crop plot in
/// `village_layout::FARMS` is sown with its own crop.
fn crop_fields(dx: i32, dy: i32, dz: i32, seed: u64) -> Option<BlockId> {
    use crate::village_farm::{cell, Plot as Farm, Sowing};
    for f in FARMS.iter().filter(|f| f.is_crop()) {
        if f.rect.has(dx, dz) {
            let farm = Farm {
                x0: f.rect.x0,
                x1: f.rect.x1,
                z0: f.rect.z0,
                z1: f.rect.z1,
                gate_z: f.gate.1,
                sowing: plot_sowing(f, seed),
            };
            if dy >= 1 {
                let wood = wood_for(terrane_core::terrain::spawn_biome(seed));
                let head = crate::blocks::REGISTRY.id_of("hay_bale").expect("hay bale");
                if let Some(b) = crate::village_farm::scarecrow(
                    &farm,
                    dx,
                    dy,
                    dz,
                    crate::carpentry::fence_id(wood),
                    head,
                ) {
                    return Some(b);
                }
            }
            return cell(&farm, dx, dy, dz, seed);
        }
    }
    None
}

/// The fence round each crop plot, in the village's wood, with a log post and a lantern at every corner
/// (`village_farm::ring`).
fn crop_ring(dx: i32, dy: i32, dz: i32, seed: u64) -> Option<BlockId> {
    use crate::village_farm::{ring, Plot as Farm, RingBlocks, Sowing};
    for f in FARMS.iter().filter(|f| f.is_crop()) {
        let r = &f.rect;
        if (r.x0 - 1..=r.x1 + 1).contains(&dx) && (r.z0 - 1..=r.z1 + 1).contains(&dz) {
            let wood = wood_for(terrane_core::terrain::spawn_biome(seed));
            let farm = Farm {
                x0: r.x0,
                x1: r.x1,
                z0: r.z0,
                z1: r.z1,
                gate_z: f.gate.1,
                sowing: Sowing::Wheat,
            };
            let blocks = RingBlocks {
                fence: crate::carpentry::fence_id(wood),
                log: wood_ids(wood).1,
                lantern: lantern_id(Attach::Floor),
                gate: [
                    crate::fence_gates::gate_id(wood, 0),
                    crate::fence_gates::gate_id(wood, 1),
                ],
            };
            // A tree or anything else already standing in the cell keeps it.
            return ring(&farm, f.gate, dx, dy, dz, blocks)
                .filter(|_| block(dx, dy, dz, seed).is_none());
        }
    }
    None
}

/// A compost bin and a hay stack outside each crop plot's gate (`village_farm::yard`).
fn crop_yard(dx: i32, dy: i32, dz: i32, seed: u64) -> Option<BlockId> {
    use crate::village_farm::{yard, Plot as Farm, Sowing};
    for f in FARMS.iter().filter(|f| f.is_crop()) {
        let r = &f.rect;
        let side_x = if f.gate.0 < r.x0 { r.x0 - 3 } else { r.x1 + 3 };
        if (dx - side_x).abs() == 0 && (r.z0 - 4..=r.z1 + 4).contains(&dz) {
            let farm = Farm {
                x0: r.x0,
                x1: r.x1,
                z0: r.z0,
                z1: r.z1,
                gate_z: f.gate.1,
                sowing: Sowing::Wheat,
            };
            let id = |n: &str| crate::blocks::REGISTRY.id_of(n).expect("yard block");
            // The barrel faces the field: east when the yard is west of it, west when east.
            let barrel = id(if side_x < r.x0 {
                "barrel_e"
            } else {
                "barrel_w"
            });
            let b = yard(
                &farm,
                side_x,
                dx,
                dy,
                dz,
                [id("compost_bin"), id("hay_bale"), barrel],
            )?;
            return block(dx, dy, dz, seed).is_none().then_some(b);
        }
    }
    None
}

/// A fence on the ring round a rectangle: plank rails at dy 1, birch posts at dy 1 and 2 at each corner and
/// every three blocks along each side.
fn fence_block(r: Rect, dx: i32, dy: i32, dz: i32) -> Option<B> {
    let west_east = dx == r.x0 - 1 || dx == r.x1 + 1;
    let corner = west_east && (dz == r.z0 - 1 || dz == r.z1 + 1);
    let post = corner
        || if west_east {
            (dz - (r.z0 - 1)) % 3 == 0
        } else {
            (dx - (r.x0 - 1)) % 3 == 0
        };
    if post && dy <= 2 {
        return Some(B::Birch);
    }
    if dy == 1 {
        return Some(B::Plank);
    }
    None
}

/// Apple trees on a grid four blocks apart, one tree per cell of the grid. A trunk of three, then a round
/// canopy of autumn leaves: a 3 by 3 layer, then a plus on top.
fn orchard(r: Rect, dx: i32, dy: i32, dz: i32, seed: u64) -> Option<B> {
    let u = (dx - (r.x0 + 2)).rem_euclid(4);
    let v = (dz - (r.z0 + 2)).rem_euclid(4);
    // Offset from the nearest tree centre, in -1..=2. 3 is the block on the far side of a centre at -1.
    let ox = if u == 3 { -1 } else { u };
    let oz = if v == 3 { -1 } else { v };
    if ox == 0 && oz == 0 && (1..=3).contains(&dy) {
        return Some(B::Trunk);
    }
    if ox.abs() > 1 || oz.abs() > 1 {
        return None;
    }
    let leaf = leaf_of(seed, dx, dz, 0.4);
    match dy {
        4 => Some(leaf),
        5 if ox.abs() + oz.abs() <= 1 => Some(leaf),
        _ => None,
    }
}

/// The ground in and round the fields: tilled dirt in the wheat fields, water in the pond, its stone rim.
/// None where the field leaves the ground to the roads and the grass, including each field's gate.
fn field_ground(dx: i32, dz: i32) -> Option<B> {
    for f in FARMS.iter() {
        if f.rect.has(dx, dz) {
            return match f.kind {
                // The crop module lays the water rows and crops on top of this dirt (`village_farm`).
                FarmKind::Wheat | FarmKind::Barley => Some(B::Dirt),
                FarmKind::Pond => Some(B::Water),
                FarmKind::Orchard | FarmKind::Pasture => None,
            };
        }
        if f.rect.ring(dx, dz) && f.kind == FarmKind::Pond && (dx, dz) != f.gate {
            return Some(B::Stone);
        }
    }
    None
}

/// Props at ground level and just above it: lantern posts, barrels, a bench, a cart, a hay stack and flower beds.
fn props(dx: i32, dy: i32, dz: i32, seed: u64) -> Option<B> {
    if let Some(b) = bush(dx, dy, dz, seed) {
        return Some(b);
    }
    for &(a, b) in FENCES.iter() {
        if let Some(bl) = fence(dx, dy, dz, a, b) {
            return Some(bl);
        }
    }
    for &(x0, x1, z0, z1) in FLOWER_BEDS.iter() {
        if (x0..=x1).contains(&dx) && (z0..=z1).contains(&dz) && dy == 1 {
            // Roses grow in turf only: the roads wobble with the seed, so a bed cell on a road stays bare.
            let r = rand(seed ^ salt::VILLAGE_ROCK, dx, dz);
            let turf = matches!(surface(dx, dz, seed), None | Some(B::WornGrass));
            return (turf && r < 0.6).then_some(B::Rose);
        }
    }
    None
}

/// The plaza's four corner lampposts (fences, in `state_block`).
const CORNER_POSTS: [(i32, i32); 0] = [];

/// Which way a lamppost's arm reaches: one block toward the plaza along the axis it is farther out on, so the lantern
/// hangs over the way in.
fn lamppost_arm(x: i32, z: i32) -> (i32, i32) {
    if x.abs() >= z.abs() {
        (-x.signum(), 0)
    } else {
        (0, -z.signum())
    }
}

/// The fence pieces of the lamppost at (`x`, `z`): a post of four fences and one more at its top, out over the way in,
/// which the post's top joins with a rail (`carpentry`). The lantern that hangs from the arm is a state block too
/// (`lamppost_lantern`). Fences are state blocks, so they exist at full detail only, like the lanterns.
fn lamppost_fence(x: i32, z: i32, dx: i32, dy: i32, dz: i32) -> Option<BlockId> {
    let fence = crate::carpentry::fence_id(0);
    if (dx, dz) == (x, z) {
        return match dy {
            // A stone footing, a tall fence post and a slab cap.
            1 => Some(lamp_stone("stone_brick")),
            2..=5 => Some(fence),
            6 => Some(lamp_stone("stone_brick_slab")),
            _ => None,
        };
    }
    let (ax, az) = lamppost_arm(x, z);
    ((dx, dz) == (x + ax, z + az) && dy == 5).then_some(fence)
}

fn lamp_stone(name: &str) -> BlockId {
    static IDS: std::sync::OnceLock<[BlockId; 2]> = std::sync::OnceLock::new();
    let ids = IDS.get_or_init(|| {
        let id = |n: &str| crate::blocks::REGISTRY.id_of(n).expect("lamp stone");
        [id("stone_brick"), id("stone_brick_slab")]
    });
    if name == "stone_brick" {
        ids[0]
    } else {
        ids[1]
    }
}

/// The lantern under the arm of the lamppost at (`x`, `z`), if (`dx`, `dy`, `dz`) is its cell.
fn lamppost_lantern(x: i32, z: i32, dx: i32, dy: i32, dz: i32) -> Option<BlockId> {
    let (ax, az) = lamppost_arm(x, z);
    ((dx, dz) == (x + ax, z + az) && dy == 4).then_some(lantern_id(Attach::Ceiling))
}

/// How far a lamppost may move off a walkway, in blocks.
const LAMP_SHIFT: i32 = 4;
const LAMP_COUNT: usize = LANTERNS.len() + CORNER_POSTS.len();

thread_local! {
    static LAMP_CACHE: std::cell::RefCell<Option<(u64, Vec<u32>, [(i32, i32); LAMP_COUNT])>> =
        const { std::cell::RefCell::new(None) };
}

/// Where the lampposts of `seed` stand. A post listed in `LANTERNS` that lands on a road's paving (the roads wind
/// differently per seed) steps aside to the nearest cell beside the road, where its post, arm and lantern are clear.
/// The ones on the plaza's paving stay where they are. Cached per thread: it depends on the seed and the arriving trails.
fn lamp_spots(seed: u64) -> [(i32, i32); LAMP_COUNT] {
    let key: Vec<u32> = approaches(seed).iter().map(|a| a.to_bits()).collect();
    if let Some(found) = LAMP_CACHE.with(|c| match &*c.borrow() {
        Some((s, k, spots)) if *s == seed && *k == key => Some(*spots),
        _ => None,
    }) {
        return found;
    }
    let mut spots = [(0, 0); LAMP_COUNT];
    for (i, &(x, z)) in LANTERNS.iter().chain(CORNER_POSTS.iter()).enumerate() {
        spots[i] = lamp_spot(seed, x, z);
    }
    LAMP_CACHE.with(|c| *c.borrow_mut() = Some((seed, key, spots)));
    spots
}

/// Whether a lamppost may stand at (`x`, `z`): outside the plaza's paving the cell must be beside a road, not on it,
/// and the post, its arm and the lantern must stand in clear air with ground under the post.
fn lamp_fits(seed: u64, x: i32, z: i32) -> bool {
    let r = ((x * x + z * z) as f32).sqrt();
    let plaza = r < disc_edge(x, z, seed) - 1.0;
    if !plaza {
        if crate::buttons::layout::ground(x, z).is_some() || field_ground(x, z).is_some() {
            return false;
        }
        match path_edge(x, z, seed) {
            Some((e, _)) if e < 0.6 => return false,
            _ => {}
        }
    }
    let (ax, az) = lamppost_arm(x, z);
    let clear = (1..=6)
        .all(|dy| block(x, dy, z, seed).is_none() && block(x + ax, dy, z + az, seed).is_none());
    // And never against a building: two blocks of air round the post at floor, eave and roof height.
    clear
        && (-2..=2).all(|i| {
            (-2..=2).all(|j| {
                [1, 3, 6]
                    .iter()
                    .all(|&dy| block(x + i, dy, z + j, seed).is_none())
            })
        })
}

fn lamp_spot(seed: u64, x: i32, z: i32) -> (i32, i32) {
    if lamp_fits(seed, x, z) {
        return (x, z);
    }
    for d in 1..=LAMP_SHIFT {
        for ox in -d..=d {
            for oz in -d..=d {
                if ox.abs().max(oz.abs()) != d {
                    continue;
                }
                // Beside a road, not far from it: the verge, where a lamp belongs.
                let near_road = path_edge(x + ox, z + oz, seed).is_some_and(|(e, _)| e < 2.2);
                if near_road && lamp_fits(seed, x + ox, z + oz) {
                    return (x + ox, z + oz);
                }
            }
        }
    }
    // Nowhere clear of the buildings and trees: this post is left out.
    (1_000_000, 1_000_000)
}

/// The market's lantern: hung from the ridge beam (at dy 3) behind the counter.
const MARKET_LANTERN: (i32, i32, i32) = (-1 + MARKET_SHIFT, 3, 17);
/// The market stands east of the south avenue, not across it.
const MARKET_SHIFT: i32 = 8;

/// The block-table name of a roof block that has stairs and slabs, or none where the roof has neither.
fn roof_name(b: B) -> Option<&'static str> {
    Some(match b {
        B::Tile => "tile",
        B::Thatch => "thatch",
        B::DarkStone => "dark_stone",
        B::Plank => "plank",
        B::Stone => "stone",
        B::Cobble => "cobble",
        _ => return None,
    })
}

/// The stair material of a roof block: an index into `blocks::STAIR_BASES`.
fn roof_stair_material(b: B) -> Option<usize> {
    let name = roof_name(b)?;
    crate::blocks::STAIR_BASES.iter().position(|&n| n == name)
}

/// The kit roof of a gabled house, in the house's own cells (`lx` 0..w, `lz` 0 the front wall): a block of eave and of
/// gable overhang, the ridge along the width. `None` for a hip or a steep roof, which stay hand-built.
fn gable_of(h: &House, seed: u64) -> Option<crate::building_kit::Gable> {
    let name = roof_name(themed(seed, h.roof))?;
    (h.gable && !h.steep).then_some(crate::building_kit::Gable {
        footprint: [0, h.w - 1, 0, h.d - 1],
        ridge: crate::building_kit::Ridge::AlongX,
        eave_dy: h.wall + 1,
        eave_over: 1,
        end_over: 1,
        roof: name,
        drip: name,
        ridge_block: name,
    })
}

/// The stair that stands where `house` puts a roof block on a slope, if (`dx`, `dy`, `dz`) is such a cell. A roof is one
/// block thick and rises one block for each block in from the eaves, so a bottom stair facing down the slope smooths each
/// step into a half step. The ridge (where the two sides meet on one row) stays a whole block. `house` keeps the roof
/// block in this cell too, which is what a coarse level of detail draws; at the finest level the stair takes it over.
fn roof_stair(h: &House, dx: i32, dy: i32, dz: i32, seed: u64) -> Option<BlockId> {
    use crate::stairs::{stair_id, Half, Stair};
    if dy <= h.wall {
        return None;
    }
    let (u, v) = turn(dx - h.cx, dz - h.cz, (4 - h.rot) % 4);
    let (lx, lz) = (u + h.w / 2, v + h.d / 2);
    if lx < -1 || lx > h.w || lz < -1 || lz > h.d {
        return None;
    }
    let roof = themed(seed, h.roof);
    if house(h, dx, dy, dz) != Some(h.roof) {
        return None;
    }
    if let Some(g) = gable_of(h, seed) {
        let crate::building_kit::Piece::Stair {
            facing, top: false, ..
        } = g.at(lx, dy, lz)?
        else {
            return None;
        };
        let [x, z] = facing.step();
        return Some(stair_id(
            roof_stair_material(roof)?,
            Stair {
                facing: world_dir(h, x, z),
                half: Half::Bottom,
            },
        ));
    }
    // The way the roof rises from this cell, in the house's own turn: the sides that are closest give the slope.
    // Hip roofs (the kit has no hip).
    let sides: [(i32, (i32, i32)); 4] = [
        (lz + 1, (0, 1)),
        (h.d - lz, (0, -1)),
        (lx + 1, (1, 0)),
        (h.w - lx, (-1, 0)),
    ];
    let t = sides.iter().map(|s| s.0).min()?;
    if dy != h.wall + 1 + t {
        return None;
    }
    let near: Vec<(i32, i32)> = sides.iter().filter(|s| s.0 == t).map(|s| s.1).collect();
    // Two opposite sides equally close: the ridge, a whole block.
    if near.len() > 1
        && near
            .iter()
            .any(|a| near.iter().any(|b| a.0 == -b.0 && a.1 == -b.1))
    {
        return None;
    }
    let (hx, hz) = near[0];
    let (wx, wz) = turn(hx, hz, h.rot);
    let material = roof_stair_material(roof)?;
    Some(stair_id(
        material,
        Stair {
            facing: dir_of(-wx, -wz),
            half: Half::Bottom,
        },
    ))
}

/// The lanterns of one house, as state blocks, if (`dx`, `dy`, `dz`) is one of their cells.
///
/// Every house hangs a lantern under its front eave, over the door. A lit house also mounts one on its front wall on
/// each side of the door, at window height. The smithy's front is open, so its lantern hangs from the beam over the
/// opening. A wall lantern goes on the outside of the wall (local `lz = -1`) and leans on the wall block behind it.
/// The cell must be clear (a test checks it), and so must the block it leans on.
fn house_lantern(h: &House, dx: i32, dy: i32, dz: i32) -> Option<BlockId> {
    if !(2..=h.wall).contains(&dy) {
        return None;
    }
    let (u, v) = turn(dx - h.cx, dz - h.cz, (4 - h.rot) % 4);
    let (lx, lz) = (u + h.w / 2, v + h.d / 2);
    let door = h.w / 2;
    if lz == -1 && lx == door && dy == h.wall {
        // Under the eave, over the door: the roof overhangs the front wall by one block.
        return (!h.smithy).then_some(lantern_id(Attach::Ceiling));
    }
    if h.smithy && lz == 0 && lx == door && dy == h.wall - 1 {
        // Under the beam over the open front.
        return Some(lantern_id(Attach::Ceiling));
    }
    if h.lit && !h.smithy && lz == -1 && dy == 3 && (lx == door - 1 || lx == door + 1) {
        // Mounted on the front wall beside the door. The wall block behind it must be plain wall, not a window.
        let window = window_cols(h).contains(&lx)
            || detail::banner_spots(h)
                .iter()
                .any(|s| s.0 == lx && s.1 == -1);
        if !window {
            // The wall lies toward local +z; turned to the world it is the direction the house's back faces.
            let (wx, wz) = turn(0, 1, h.rot);
            return Some(lantern_id(Attach::Wall(dir_of(wx, wz))));
        }
    }
    None
}

/// The direction of a unit step in x and z.
fn dir_of(x: i32, z: i32) -> Dir {
    match (x, z) {
        (1, 0) => Dir::East,
        (-1, 0) => Dir::West,
        (0, 1) => Dir::South,
        _ => Dir::North,
    }
}

/// The lanterns of the spawn village that are state blocks (a lantern hanging, or mounted on a wall), by offset from
/// spawn. They lean on blocks that `block` describes, so the two together are the village; the lantern cell itself
/// is clear in `block`. Standing lanterns (the cairn, the bell tower tip, the forge) are plain `Block::Lantern`,
/// which is the lantern's floor state.
pub fn state_block(dx: i32, dy: i32, dz: i32, seed: u64) -> Option<BlockId> {
    if let Some(b) = plaza::state(dx, dy, dz, seed) {
        return Some(b);
    }
    if let Some(b) = avenue_state(dx, dy, dz, seed) {
        return Some(b);
    }
    if (1..=3).contains(&dy) {
        if let Some(b) = crop_ring(dx, dy, dz, seed) {
            return Some(b);
        }
    }
    if (1..=2).contains(&dy) {
        if let Some(b) = crop_yard(dx, dy, dz, seed) {
            return Some(b);
        }
    }
    if dy <= 3 {
        if let Some(b) = crop_fields(dx, dy, dz, seed) {
            return Some(b);
        }
    }
    if let Some(b) = ring::state(dx, dy, dz, seed) {
        return Some(b);
    }
    if (0..=HEIGHT).contains(&dy) {
        for (i, h) in HOUSES.iter().enumerate() {
            if let Some(b) = house_state(h, i, dx, dy, dz, seed) {
                return Some(b);
            }
        }
    }
    if !(1..=9).contains(&dy) {
        return None;
    }
    // Only cells near a lamppost need its (cached) place.
    let near = LANTERNS
        .iter()
        .chain(CORNER_POSTS.iter())
        .any(|&(x, z)| (dx - x).abs() <= LAMP_SHIFT + 1 && (dz - z).abs() <= LAMP_SHIFT + 1);
    if near {
        for (x, z) in lamp_spots(seed) {
            if let Some(b) = lamppost_fence(x, z, dx, dy, dz) {
                return Some(b);
            }
            if let Some(b) = lamppost_lantern(x, z, dx, dy, dz) {
                return Some(b);
            }
        }
    }
    if let Some(b) = market_state(dx - MARKET_SHIFT, dy, dz) {
        return Some(b);
    }
    if (dx, dy, dz) == (MARKET_LANTERN.0, MARKET_LANTERN.1, MARKET_LANTERN.2) {
        return Some(lantern_id(Attach::Ceiling));
    }
    for h in HOUSES.iter() {
        if let Some(b) = house_lantern(h, dx, dy, dz) {
            return Some(b);
        }
        if let Some(b) = roof_stair(h, dx, dy, dz, seed) {
            return Some(b);
        }
    }
    None
}

/// A bush: a 2 by 2 cushion of light leaves at dy 1, most cells filled, with one leaf on top of its corner.
fn bush(dx: i32, dy: i32, dz: i32, seed: u64) -> Option<B> {
    for &(bx, bz) in BUSHES.iter() {
        if !((bx..=bx + 1).contains(&dx) && (bz..=bz + 1).contains(&dz)) {
            continue;
        }
        if dy == 1 {
            return (rand(seed ^ salt::VILLAGE_ROCK, dx, dz) < 0.85)
                .then_some(leaf_of(seed, dx, dz, 0.5));
        }
        if dy == 2 && (dx, dz) == (bx, bz) {
            return Some(leaves(seed)[1]);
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

/// Ground level outside the buildings: the stone disc with its marble ring, the fields' ground, and the roads.
/// Roads are cobbled or dirt in their core, graveled at the verge, and trodden grass beyond that.
fn ground(dx: i32, dy: i32, dz: i32, seed: u64) -> Option<B> {
    if dy != 0 {
        return None;
    }
    let r = ((dx * dx + dz * dz) as f32).sqrt();
    let edge = disc_edge(dx, dz, seed);
    if r < edge {
        return plaza::surface_b(dx, dz, seed, true, r > edge - 1.4);
    }
    // The walled side gardens and the flower strips beside the avenues, between the apron and the ring road.
    if let Some(b) = plaza::surface_b(dx, dz, seed, false, false) {
        return Some(b);
    }
    // The avenue's mouth: the pad's paving flares out to meet the disc's rim, so the two read as one space.
    if crate::buttons::layout::ENABLED && (13..14).contains(&dx) && (-1..=PAD_MOUTH_Z).contains(&dz)
    {
        return Some(B::Cobble);
    }
    if let Some(b) = crate::buttons::layout::ground(dx, dz) {
        return Some(b);
    }
    // A straight paved approach to every farm's gate, so the winding farm road always meets it square.
    if farm_approach(dx, dz) {
        return Some(path_core(true, dx, dz, seed));
    }
    // The four avenues: a marble core with a cobble trim, from the plaza's disc to the gates.
    if let Some((_, across)) = layout::avenue(dx, dz, layout::AVENUE_TRIM) {
        let roll = rand(seed ^ salt::VILLAGE_STONE_EDGE, dx, dz);
        return Some(if across.abs() <= layout::AVENUE_CORE {
            B::Stone
        } else if roll < 0.7 {
            B::Cobble
        } else {
            B::Stone
        });
    }
    if let Some(b) = field_ground(dx, dz) {
        return Some(b);
    }
    let road = path_edge(dx, dz, seed);
    // `e` is the signed distance to a road's edge: negative inside the core.
    if let Some((e, stone)) = road {
        if e < 0.0 {
            return Some(path_core(stone, dx, dz, seed));
        }
    }
    if ring::path(dx, dz, seed) {
        return Some(if rand(seed ^ salt::VILLAGE_ROCK, dx, dz) < 0.75 {
            B::Path
        } else {
            B::Gravel
        });
    }
    let roll = rand(seed ^ salt::VILLAGE_STONE_EDGE, dx, dz);
    // The apron: past the marble rim a band of worn cobble, thinning outward, so the marble does not stop against turf.
    // The roads cross it as their own cores (above).
    let past_rim = r - edge;
    // The inner band is solid, so a coarse level's 2 by 2 cell next to the rim is all paving or none, never half.
    if past_rim < 2.0 && (past_rim < 1.5 || roll < 0.8 - 0.35 * past_rim) {
        return Some(themed_road(seed, B::Cobble));
    }
    let (e, _) = road?;
    if e < 0.8 && roll < 0.55 {
        return Some(B::Gravel);
    }
    if e < 1.6 && roll < 0.35 {
        return Some(B::WornGrass);
    }
    None
}

/// The few cells straight out from a farm's gate, three wide: the way in that the farm road runs into.
fn farm_approach(dx: i32, dz: i32) -> bool {
    FARMS.iter().any(|f| {
        let (gx, gz) = f.gate;
        let q = f.rect;
        let (ox, oz) = if gx < q.x0 {
            (-1, 0)
        } else if gx > q.x1 {
            (1, 0)
        } else if gz < q.z0 {
            (0, -1)
        } else {
            (0, 1)
        };
        (1..=4).any(|k| {
            let (cx, cz) = (gx + ox * k, gz + oz * k);
            (dx - cx).abs() <= oz.abs() && (dz - cz).abs() <= ox.abs()
        })
    })
}

/// The core of a road, in mixed tones so it reads as worn stone or trodden earth rather than one flat colour.
/// Cobbled roads mix cobble, stone and gravel; dirt roads mix path, dirt and gravel. Each cell draws its own tone.
fn path_core(stone: bool, dx: i32, dz: i32, seed: u64) -> B {
    let r = rand(
        seed ^ salt::VILLAGE_STONE_EDGE,
        dx.wrapping_add(4001),
        dz.wrapping_sub(2003),
    );
    let b = match (stone, r) {
        (true, r) if r < 0.55 => B::Cobble,
        (true, r) if r < 0.8 => B::Stone,
        (true, _) => B::Gravel,
        (false, r) if r < 0.55 => B::Path,
        (false, r) if r < 0.8 => B::Dirt,
        (false, _) => B::Gravel,
    };
    themed_road(seed, b)
}

/// Road core blocks per biome: a desert road is sand and gravel, not cobble.
fn themed_road(seed: u64, b: B) -> B {
    match (terrane_core::terrain::spawn_biome(seed), b) {
        (Biome::Desert, B::Cobble | B::Path) => B::Sand,
        _ => b,
    }
}

/// The signed distance from a point to the nearest village road's edge, and whether that road is cobbled there.
/// Each road is wobbled by a slow noise, so it winds rather than running straight. Negative inside the road.
fn path_edge(dx: i32, dz: i32, seed: u64) -> Option<(f32, bool)> {
    let (x, z) = (dx as f32, dz as f32);
    let wob =
        |a: f32, b: f32| (fbm(seed ^ salt::VILLAGE_WOBBLE, a * 0.05, b * 0.05, 2) - 0.5) * 6.0;
    let (px, pz) = (x + wob(x, z), z + wob(z, x));
    let mut best: Option<(f32, bool)> = None;
    let mut consider = |e: f32, stone: bool| {
        if best.is_none_or(|b| e < b.0) {
            best = Some((e, stone));
        }
    };
    // The house paths: a straight run from each door to the avenue it faces, one block half-width.
    for h in HOUSES.iter() {
        let (fx, fz) = h.front();
        let (fx, fz) = (fx as f32, fz as f32);
        let (ax, az) = if h.rot % 2 == 1 { (0.0, fz) } else { (fx, 0.0) };
        let (d, _) = segment_distance(px, pz, ax, az, fx, fz);
        consider(d - 1.0, h.stone_path);
    }
    for (pts, stone) in ROADS.iter() {
        let (e, s) = polyline_edge(px, pz, pts, *stone);
        consider(e, s);
    }
    // The ring road round the village: every house path, spoke and field road meets it, and so does any trail that
    // runs in from the wild towards the plaza, whichever way it comes (the ring is closed, so it cannot miss).
    consider(
        ((px * px + pz * pz).sqrt() - RING_R).abs() - RING_HALF,
        true,
    );
    // The roads to the gates, one along each bearing a world trail arrives by.
    for_exits(seed, |a| {
        let (c, s) = (a.cos(), a.sin());
        let pts = [
            (RING_R * c, RING_R * s),
            (GATE_R * c, GATE_R * s),
            (GATE_ROAD_END * c, GATE_ROAD_END * s),
        ];
        // Straight, not wobbled: the gate's posts stand square to it.
        let (e, stone) = polyline_edge(x, z, &pts, true);
        consider(e, stone);
    });
    best
}

/// The signed edge distance from a point to a polyline road, tapering from `ROAD_HALF_NEAR` to `ROAD_HALF_FAR`
/// over its length. The road is cobbled only in its first 45 per cent, and only if `stone` is set.
fn polyline_edge(px: f32, pz: f32, pts: &[(f32, f32)], stone: bool) -> (f32, bool) {
    let total: f32 = pts.windows(2).map(|w| seg_len(w[0], w[1])).sum();
    let mut along = 0.0f32;
    let mut best = (f32::MAX, false);
    for w in pts.windows(2) {
        let len = seg_len(w[0], w[1]);
        let (d, t) = segment_distance(px, pz, w[0].0, w[0].1, w[1].0, w[1].1);
        let frac = (along + t * len) / total.max(1.0);
        let half = ROAD_HALF_NEAR - (ROAD_HALF_NEAR - ROAD_HALF_FAR) * frac;
        let e = d - half;
        if e < best.0 {
            best = (e, stone && frac < 0.45);
        }
        along += len;
    }
    best
}

fn seg_len(a: (f32, f32), b: (f32, f32)) -> f32 {
    ((b.0 - a.0).powi(2) + (b.1 - a.1).powi(2)).sqrt()
}

/// Distance from (px, pz) to the segment from (ax, az) to (bx, bz), and the fraction along it (0 to 1)
/// of the closest point.
fn segment_distance(px: f32, pz: f32, ax: f32, az: f32, bx: f32, bz: f32) -> (f32, f32) {
    let (dx, dz) = (bx - ax, bz - az);
    let t = (((px - ax) * dx + (pz - az) * dz) / (dx * dx + dz * dz)).clamp(0.0, 1.0);
    let (cx, cz) = (ax + dx * t - px, az + dz * t - pz);
    ((cx * cx + cz * cz).sqrt(), t)
}

// ---- biome woods, doors, beds and stations -------------------------------------------------------------------------

/// The village's wood for each spawn biome, as an index into `blocks::DOORS` (0 oak, 1 birch, 3 spruce, 4 maple,
/// 5 acacia, 6 willow, 7 palm). Its planks and logs replace the authored oak planks and trunks; its door hangs in every
/// doorway. Stone and plaster walls (`THEMES`) stay; floors, frames and furniture take the wood.
fn wood_for(biome: Biome) -> usize {
    match biome {
        Biome::Forest | Biome::Cherry => 1,
        Biome::PineForest | Biome::OldGrowth | Biome::Snow | Biome::Highland => 3,
        Biome::Autumn | Biome::MapleSpruce => 4,
        Biome::Steppe => 5,
        Biome::Marsh => 6,
        Biome::Desert | Biome::Beach => 7,
        Biome::Meadow | Biome::Ocean => 0,
    }
}

/// The stair to a two-storey house's loft: three steps up the inside of the right wall (`lx = w - 2`) from the front,
/// `lz` 1 to 3 at `dy` 1 to 3, landing on the upper floor at `lz` 4. Its material index matches `wood_for` (the first
/// eight `blocks::STAIR_BASES` are the door woods in the same order).
fn loft_stair(h: &House, lx: i32, lz: i32, dy: i32) -> bool {
    h.two && lx == h.w - 2 && (1..=3).contains(&lz) && dy == lz
}

/// The hole in the upper floor over the loft stair, so the climb has headroom.
fn stairwell(h: &House, lx: i32, lz: i32) -> bool {
    h.two && lx == h.w - 2 && (1..=3).contains(&lz)
}

/// (plank, log) block ids of a door wood. Oak is the authored `Plank` and `Trunk`.
fn wood_ids(wood: usize) -> (BlockId, BlockId) {
    static IDS: std::sync::OnceLock<Vec<(BlockId, BlockId)>> = std::sync::OnceLock::new();
    IDS.get_or_init(|| {
        let id = |n: &str| crate::blocks::REGISTRY.id_of(n).expect("village wood");
        crate::blocks::DOORS
            .iter()
            .map(|&(plank, _)| match plank {
                "plank" => (B::Plank as BlockId, B::Trunk as BlockId),
                "birch_plank" => (id("birch_plank"), B::Birch as BlockId),
                "dark_plank" => (id("dark_plank"), B::Trunk as BlockId),
                p => (id(p), id(&p.replace("_plank", "_log"))),
            })
            .collect()
    })[wood]
}

fn station(name: &str) -> BlockId {
    crate::blocks::REGISTRY
        .id_of(name)
        .expect("village station")
}

/// A local step (house frame) as a world direction for house `h`.
fn world_dir(h: &House, x: i32, z: i32) -> Dir {
    let (wx, wz) = turn(x, z, h.rot);
    dir_of(wx, wz)
}

/// A two-cell bed whose head lies at local (`hx`, `hz`) and foot one step back along (`fx`, `fz`) toward the head.
/// Returns the bed id for local cell (`lx`, `lz`), if it is one of the two.
fn bed_cell(
    h: &House,
    colour: usize,
    head: (i32, i32),
    toward: (i32, i32),
    lx: i32,
    lz: i32,
) -> Option<BlockId> {
    let foot = (head.0 - toward.0, head.1 - toward.1);
    let is_head = (lx, lz) == head;
    if !is_head && (lx, lz) != foot {
        return None;
    }
    let bed = terrane_core::bed::Bed {
        facing: world_dir(h, toward.0, toward.1),
        head: is_head,
    };
    Some(crate::beds::bed_id(colour, bed.index()))
}

/// The bed colour of house `i`: drawn from a warm sunset set so a village reads as one palette, not sixteen.
fn bed_colour(seed: u64, i: usize) -> usize {
    const WARM: [&str; 6] = ["red", "orange", "yellow", "brown", "purple", "light_blue"];
    let pick = WARM
        [(rand(seed ^ salt::VILLAGE_ROCK, i as i32, 77) * WARM.len() as f32) as usize % WARM.len()];
    (0..crate::blocks::WOOL_DEFS.len())
        .find(|&c| crate::beds::colour_name(c) == pick)
        .unwrap_or(0)
}

/// Furniture that is a real block of the game (beds, crafting table, furnace, anvil, chest, enchanting table) at house
/// `h`'s local cell (`lx`, `lz`) and height `dy`. These work: a bed sleeps, a station opens its menu.
fn furnishing(h: &House, i: usize, lx: i32, lz: i32, dy: i32, seed: u64) -> Option<BlockId> {
    let (w, d) = (h.w, h.d);
    let (mid, ex, ez) = (w / 2, w - 2, d - 2);
    if lx == mid && lz <= 2 {
        return None; // the way in from the door
    }
    if loft_stair(h, lx, lz, dy) {
        let stair = crate::stairs::Stair {
            facing: world_dir(h, 0, -1),
            half: crate::stairs::Half::Bottom,
        };
        return Some(crate::stairs::stair_id(
            wood_for(terrane_core::terrain::spawn_biome(seed)),
            stair,
        ));
    }
    let _ = (i, dy, lx, lz, mid, ex, ez, w, d);
    None
}

/// Whether a banner column at world offset (`dx`, `dz`) has both its cells clear (a tree may stand in front of it).
fn banner_clear(h: &House, dx: i32, dz: i32, low: i32, seed: u64) -> bool {
    let _ = h;
    (low..=low + 1).all(|dy| block(dx, dy, dz, seed).is_none())
}

/// The painted designs of the village's banners, by lower cell, for a plaza at `centre` (x, z) on ground `ground` (the
/// top block of the ground at the plaza). A world keeps designs by absolute cell, so the app adds these when it opens
/// a seed, without replacing a design the player has saved.
pub fn banner_designs(
    seed: u64,
    centre: [i32; 2],
    ground: i32,
) -> Vec<([i32; 3], crate::banner_designs::Design)> {
    let mut out = Vec::new();
    for (i, h) in HOUSES.iter().enumerate() {
        let (code, _, ink) = detail::banner_look(h, i, seed);
        let Some(glyph) = crate::banner_designs::known_glyph(code) else {
            continue;
        };
        let state = crate::banners::Banner {
            wall: true,
            side: world_dir(h, 0, 1),
        }
        .index();
        for (lx, lz, low) in detail::banner_spots(h) {
            let (u, v) = turn(lx - h.w / 2, lz - h.d / 2, h.rot);
            if !banner_clear(h, h.cx + u, h.cz + v, low, seed) {
                continue;
            }
            out.push((
                [centre[0] + h.cx + u, ground + low, centre[1] + h.cz + v],
                crate::banner_designs::Design { glyph, ink, state },
            ));
        }
    }
    out
}

/// The state-block layer of house `i`: its wood (planks and logs for the authored oak), a door in its doorway, and its
/// furniture. It wins over `block` for the same cell (`SpawnContent::state_block`).
fn house_state(h: &House, i: usize, dx: i32, dy: i32, dz: i32, seed: u64) -> Option<BlockId> {
    let (u, v) = turn(dx - h.cx, dz - h.cz, (4 - h.rot) % 4);
    let (lx, lz) = (u + h.w / 2, v + h.d / 2);
    if lx < -1 || lx > h.w + 3 || lz < -1 || lz > h.d + 1 {
        return None;
    }
    let wood = wood_for(terrane_core::terrain::spawn_biome(seed));
    let inside = lx > 0 && lx < h.w - 1 && lz > 0 && lz < h.d - 1;
    if inside && dy >= 1 && dy <= h.wall {
        if let Some(b) = furnishing(h, i, lx, lz, dy, seed) {
            return Some(b);
        }
    }
    let is_door = !h.smithy && lz == 0 && lx == h.w / 2 && (1..=2).contains(&dy);
    if !is_door {
        if let Some(b) = detail::state(h, i, lx, lz, dy, seed) {
            // Outside the walls a detail never cuts into a tree or a prop standing there.
            let outside = lx < 0 || lx >= h.w || lz < 0 || lz >= h.d;
            let clear = if crate::banners::is_banner(b) {
                banner_clear(
                    h,
                    dx,
                    dz,
                    if lz < 0 { h.wall - 2 } else { h.wall - 2 },
                    seed,
                )
            } else {
                !outside
                    || matches!(
                        block(dx, dy, dz, seed),
                        None | Some(B::Thatch | B::Tile | B::DarkStone)
                    )
            };
            if clear {
                return Some(b);
            }
        }
    }
    // The door: closed, flush with the front wall's outer face, handle toward local +x. Both halves share the shape.
    if !h.smithy && lz == 0 && lx == h.w / 2 && (1..=2).contains(&dy) {
        let door = terrane_core::door::Door::new(world_dir(h, 0, -1), world_dir(h, 1, 0))?;
        return Some(crate::doors::door_id(wood, door.index()));
    }
    // A pressure plate of the village's wood in front of and behind each house door, so the door swings open for whoever
    // walks through (`plates.rs`). Never in a cell that already holds a block.
    if !h.smithy && lx == h.w / 2 && dy == 1 && (lz == -1 || lz == 1) {
        if block(dx, dy, dz, seed).is_none() {
            return Some(crate::plates::plate_id(wood, false));
        }
    }
    if wood == 0 {
        return None;
    }
    let (plank, log) = wood_ids(wood);
    match themed(seed, house(h, dx, dy, dz)?) {
        B::Plank => Some(plank),
        B::Trunk => Some(log),
        _ => None,
    }
}

#[cfg(test)]
mod interior_tests {
    use super::*;

    #[test]
    fn a_house_door_has_a_plate_of_the_village_wood_on_each_side() {
        let seed = 7;
        let wood = wood_for(terrane_core::terrain::spawn_biome(seed));
        let plates = |h: &House, i: usize| {
            let mut n = 0;
            for dx in h.cx - 12..=h.cx + 12 {
                for dz in h.cz - 12..=h.cz + 12 {
                    if let Some(b) = house_state(h, i, dx, 1, dz, seed) {
                        if crate::plates::plate_of(b) == Some((wood, false)) {
                            n += 1;
                        }
                    }
                }
            }
            n
        };
        for (i, h) in HOUSES.iter().enumerate() {
            let n = plates(h, i);
            if h.smithy {
                assert_eq!(n, 0, "the smithy has no door");
            } else {
                assert!(n >= 1 && n <= 2, "house {i} has {n} plates");
            }
        }
    }

    #[test]
    fn every_house_has_furniture_and_a_clear_way_in() {
        for (i, h) in HOUSES.iter().enumerate() {
            let pieces = detail::pieces(h, i, 7);
            let beams = h.wall;
            let n = pieces.iter().filter(|p| p.2 != beams).count();
            assert!(n >= 4, "house {i} has only {n} pieces of furniture");
            assert!(pieces
                .iter()
                .all(|p| !(p.0 == h.w / 2 && p.1 <= 2 && p.2 <= 2)));
        }
    }

    #[test]
    fn every_banner_design_sits_on_a_banner_block() {
        for seed in [7u64, 1, 2026] {
            let designs = banner_designs(seed, [0, 0], 0);
            assert!(designs.len() >= 8, "seed {seed}: {} banners", designs.len());
            for (cell, d) in designs {
                let id = state_block(cell[0], cell[1], cell[2], seed).expect("banner cell");
                let (_, b) = crate::banners::banner_of(id).expect("a banner block");
                assert_eq!(b.index(), d.state, "seed {seed} at {cell:?}");
                let up = state_block(cell[0], cell[1] + 1, cell[2], seed)
                    .unwrap_or_else(|| panic!("upper cell of {cell:?} seed {seed}"));
                assert_eq!(up, id);
            }
        }
    }

    #[test]
    fn every_biome_village_has_doors_beds_and_stations() {
        // Seeds land in different spawn biomes; each must resolve its wood, doors, beds and stations.
        for seed in 0..40u64 {
            let mut beds = 0;
            let mut doors = 0;
            for (i, h) in HOUSES.iter().enumerate() {
                for lx in 0..h.w {
                    for lz in 0..h.d {
                        for dy in 1..=h.wall {
                            let (u, v) = turn(lx - h.w / 2, lz - h.d / 2, h.rot);
                            if let Some(b) = house_state(h, i, h.cx + u, dy, h.cz + v, seed) {
                                beds += crate::beds::bed_of(b).is_some() as i32;
                                doors += crate::doors::is_door(b) as i32;
                            }
                        }
                    }
                }
            }
            assert!(beds >= 4, "seed {seed}: {beds} bed cells");
            assert!(doors >= 16, "seed {seed}: {doors} door cells");
        }
    }
}

#[cfg(test)]
mod roof_audit {
    use super::*;
    use crate::stairs::{stair_of, Half};

    /// The village half of `audit_buildings::roof_undersides_exist_and_face_the_right_way`: no upright roof stair
    /// above the drip edge has open air under it.
    #[test]
    fn no_village_roof_stair_has_a_bare_underside() {
        let stair = |x, y, z| state_block(x, y, z, 7).and_then(stair_of).map(|p| p.1);
        let mut bad = Vec::new();
        for h in HOUSES.iter() {
            let r = h.w.max(h.d) / 2 + 3;
            for x in h.cx - r..=h.cx + r {
                for z in h.cz - r..=h.cz + r {
                    for y in h.wall + 1..40 {
                        let Some(s) = stair(x, y, z).filter(|s| s.half == Half::Bottom) else {
                            continue;
                        };
                        let empty = state_block(x, y - 1, z, 7).is_none()
                            && block(x, y - 1, z, 7).is_none_or(|b| b == B::Air);
                        let [sx, sz] = s.facing.step();
                        let goes_on =
                            stair(x + sx, y - 1, z + sz).is_some_and(|d| d.half == Half::Bottom);
                        if empty && goes_on {
                            bad.push((x, y, z));
                        }
                    }
                }
            }
        }
        assert!(bad.is_empty(), "bare roof undersides: {bad:?}");
    }
}
