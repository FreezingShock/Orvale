//! The plaza and its gardens (village overhaul, 17 Dec 2026): a tiered fountain of running water at the centre, four
//! quarter beds round it cut by the four axis walks, a paved ring walk with benches, lamp pillars, and four walled side
//! gardens between the avenues just inside the ring road, with flower strips along the avenues in front of their walls.
//!
//! Two layers, like the rest of the village:
//! - `fountain` and `ground_b` are plain `Block`s, so the plaza's shape shows at every level of detail (stone, water,
//!   grass where the beds are).
//! - `state` gives the full-detail blocks: stone-family paving (stone brick, polished andesite, mossy brick), the
//!   flowing water of the fountain's falls, bed kerbs, flowers, benches, the garden walls and their lanterns. A state
//!   block takes its cell over the plain block (`gen::landmark_id`).
//!
//! The fountain's water is placed in its settled shape: the engine's flow (`terrane_core::fluid`) never runs on
//! generated water, and the test `the_fountain_water_is_already_settled` runs the flow over it and checks nothing moves,
//! so touching the fountain never drains or floods it.
//!
//! Zones by distance from the centre `r` and distance off the nearer axis `m` (`min(|x|, |z|)`):
//!
//! | Piece | Where |
//! | --- | --- |
//! | Fountain | r < 5.6: basin (r < 4.5) in a two-high kerb; pedestal, middle bowl (dy 3-4), spire and spout (dy 7) |
//! | Ring walk | 5.6 <= r < 8.2, a rosette of polished andesite and stone; benches at (3-4, 7), two blocks off the kerb, facing the fountain |
//! | Axis walks | m <= 1, from the fountain to the avenues: stone brick down the middle, polished andesite either side |
//! | Quarter beds | 8.2 <= r < `BED_OUT`, m >= 2: a slab kerb round turf, flowers, low shrubs, a lamp pillar at the inner corner |
//! | Paving | the rest of the disc: cobble and stone; the rim (outer 1.4) is stone brick with some mossy brick |
//! | Flower strips | m == 3 beside each avenue, from the disc to the ring road |
//! | Side gardens | m >= 4, `COURT_IN` <= r < `COURT_OUT`: a stone brick wall round flowers, open at the diagonal and where a road crosses |
use super::*;
use crate::stairs::{stair_id, Half, Stair};
use terrane_core::model::Dir;

/// The quarter beds end this far out; past them the plaza is plain paving up to the rim.
const BED_OUT: f32 = 10.6;
const BED_IN: f32 = 8.2;
const KERB_IN: f32 = 4.5;
const KERB_OUT: f32 = 5.6;
/// The walled side gardens, between the plaza's apron and the ring road (its inner edge is at 20.3).
const COURT_IN: f32 = 16.0;
const COURT_OUT: f32 = 20.0;
/// The middle bowl's water and rim.
const BOWL_WATER: f32 = 2.2;
const BOWL_RIM: f32 = 3.2;

fn rr(dx: i32, dz: i32) -> f32 {
    ((dx * dx + dz * dz) as f32).sqrt()
}

/// Off-axis distance.
fn m_of(dx: i32, dz: i32) -> i32 {
    dx.abs().min(dz.abs())
}

/// Block ids by name, looked up once.
struct Ids {
    stone_brick: BlockId,
    mossy_brick: BlockId,
    andesite: BlockId,
    andesite_slab: BlockId,
    brick_slab: BlockId,
    wall: BlockId,
    mossy_wall: BlockId,
    flowers: Vec<BlockId>,
    greens: Vec<BlockId>,
}

fn ids() -> &'static Ids {
    static IDS: std::sync::OnceLock<Ids> = std::sync::OnceLock::new();
    IDS.get_or_init(|| {
        let id = |n: &str| {
            crate::blocks::REGISTRY
                .id_of(n)
                .unwrap_or_else(|| panic!("plaza block {n}"))
        };
        Ids {
            stone_brick: id("stone_brick"),
            mossy_brick: id("mossy_stone_brick"),
            andesite: id("polished_andesite"),
            andesite_slab: id("polished_andesite_slab"),
            brick_slab: id("stone_brick_slab"),
            wall: id("stone_brick_wall"),
            mossy_wall: id("mossy_stone_brick_wall"),
            // Sunset-leaning flowers: warm reds and oranges, pinks, lavender and a little blue and white.
            flowers: [
                "lavender",
                "foxglove",
                "marigold",
                "poppy_orange",
                "daisy_pink",
                "daisy_white",
                "aster",
                "bluebell",
                "poppy",
                "flower_yellow",
            ]
            .iter()
            .map(|n| id(n))
            .collect(),
            greens: ["fern", "clover", "yarrow"].iter().map(|n| id(n)).collect(),
        }
    })
}

/// Which part of the plaza or its gardens a column is.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Zone {
    Basin,
    Kerb,
    RingWalk,
    AxisWalk,
    /// A quarter bed; `true` on its kerb (a bed cell with a neighbour outside the bed).
    Bed(bool),
    Paving,
    Rim,
    Strip,
    /// A side garden; `true` on its wall.
    Court(bool),
}

fn bed(dx: i32, dz: i32) -> bool {
    let r = rr(dx, dz);
    (BED_IN..BED_OUT).contains(&r) && m_of(dx, dz) >= 2
}

/// Whether a road (not an avenue) crosses the column, so the garden leaves it open.
fn on_road(dx: i32, dz: i32, seed: u64) -> bool {
    path_edge(dx, dz, seed).is_some_and(|(e, _)| e < 1.0)
}

fn court(dx: i32, dz: i32, seed: u64) -> bool {
    let r = rr(dx, dz);
    (COURT_IN..COURT_OUT).contains(&r) && m_of(dx, dz) >= 4 && !on_road(dx, dz, seed)
}

/// The zone of a column, inside the plaza's disc (`inside`) or just outside it.
pub fn zone(dx: i32, dz: i32, seed: u64, inside: bool, rim: bool) -> Option<Zone> {
    let r = rr(dx, dz);
    let m = m_of(dx, dz);
    if inside {
        if r < KERB_IN {
            return Some(Zone::Basin);
        }
        if r < KERB_OUT {
            return Some(Zone::Kerb);
        }
        if bed(dx, dz) {
            let edge = [(1, 0), (-1, 0), (0, 1), (0, -1)]
                .iter()
                .any(|&(a, b)| !bed(dx + a, dz + b));
            return Some(Zone::Bed(edge));
        }
        if rim {
            return Some(Zone::Rim);
        }
        if m <= 1 {
            return Some(Zone::AxisWalk);
        }
        if r < BED_IN {
            return Some(Zone::RingWalk);
        }
        return Some(Zone::Paving);
    }
    if court(dx, dz, seed) {
        // The wall runs round the garden, open on the inner side at the diagonal (the way in from the plaza).
        let diagonal = (dx.abs() - dz.abs()).abs() <= 1;
        let wall = [(1, 0), (-1, 0), (0, 1), (0, -1)].iter().any(|&(a, b)| {
            let (x, z) = (dx + a, dz + b);
            if court(x, z, seed) {
                return false;
            }
            // The inner edge's way in, and a road's own opening, stay open.
            let inner = rr(x, z) < COURT_IN && m_of(x, z) >= 4;
            !(inner && diagonal) && !on_road(x, z, seed)
        });
        return Some(Zone::Court(wall));
    }
    if m == 3 && (14.0..COURT_OUT).contains(&r) && !on_road(dx, dz, seed) {
        return Some(Zone::Strip);
    }
    None
}

const GRID: i32 = 22;

thread_local! {
    static ZONES: std::cell::RefCell<Option<(u64, Vec<Option<Zone>>)>> = const { std::cell::RefCell::new(None) };
}

/// `zone` for a column, from a per-seed grid computed once per thread (the roads' distance is the costly part, and
/// `state` asks it for every cell of every column).
fn cached_zone(dx: i32, dz: i32, seed: u64) -> Option<Zone> {
    if dx.abs() > GRID || dz.abs() > GRID {
        return None;
    }
    let n = (2 * GRID + 1) as usize;
    let at = (dz + GRID) as usize * n + (dx + GRID) as usize;
    ZONES.with(|c| {
        let mut c = c.borrow_mut();
        if !matches!(&*c, Some((s, _)) if *s == seed) {
            let mut v = Vec::with_capacity(n * n);
            for z in -GRID..=GRID {
                for x in -GRID..=GRID {
                    let r = rr(x, z);
                    let edge = disc_edge(x, z, seed);
                    v.push(zone(x, z, seed, r < edge, r > edge - 1.4));
                }
            }
            *c = Some((seed, v));
        }
        c.as_ref().unwrap().1[at]
    })
}

/// The plain block of a plaza column at ground level, for every level of detail.
pub fn ground_b(z: Zone, seed: u64, dx: i32, dz: i32) -> B {
    match z {
        Zone::Basin => B::Water,
        Zone::Kerb | Zone::Rim | Zone::AxisWalk => B::Stone,
        Zone::Bed(true) => B::Stone,
        Zone::Bed(false) | Zone::Strip | Zone::Court(false) => B::Grass,
        Zone::Court(true) => B::Stone,
        Zone::RingWalk => B::Stone,
        Zone::Paving => {
            if rand(seed ^ salt::VILLAGE_STONE_EDGE, dx, dz) < 0.7 {
                B::Cobble
            } else {
                B::Stone
            }
        }
    }
}

/// The full-detail paving id of a plaza column, where it differs from the plain block.
fn ground_id(z: Zone, seed: u64, dx: i32, dz: i32) -> Option<BlockId> {
    let i = ids();
    let roll = rand(seed ^ salt::VILLAGE_ROCK, dx * 3 + 1, dz * 5 - 2);
    match z {
        Zone::Kerb | Zone::Court(true) => Some(i.stone_brick),
        Zone::Bed(true) => Some(i.stone_brick),
        Zone::Rim => Some(if roll < 0.25 {
            i.mossy_brick
        } else {
            i.stone_brick
        }),
        Zone::AxisWalk => Some(if m_of(dx, dz) == 0 {
            i.stone_brick
        } else {
            i.andesite
        }),
        Zone::RingWalk => {
            // A rosette: sixteen wedges, polished andesite and plain stone in turn.
            let a = (dz as f32).atan2(dx as f32) + std::f32::consts::PI;
            let wedge = (a / std::f32::consts::TAU * 16.0) as i32;
            (wedge % 2 == 0).then_some(i.andesite)
        }
        _ => None,
    }
}

/// The fountain, as plain blocks: the basin's water, the kerb, the pedestal, the middle bowl, the spire and the spout's
/// source block. The falls between them are flowing water (`state`).
pub fn fountain(dx: i32, dy: i32, dz: i32) -> Option<B> {
    let r = rr(dx, dz);
    if r >= KERB_OUT {
        return None;
    }
    let notch = notch(dx, dz);
    match dy {
        0 if r < 1.5 => Some(B::Stone),
        0 if r < KERB_IN => Some(B::Water),
        0 | 1 if r >= KERB_IN => Some(B::Stone),
        1..=2 if r < 1.5 => Some(B::Stone),
        3 if r < 3.0 => Some(B::Stone),
        4 if r < 1.0 => Some(B::Stone),
        4 if r < BOWL_WATER => Some(B::Water),
        4 if r < BOWL_RIM && !notch => Some(B::Stone),
        5 if r < 1.0 => Some(B::Stone),
        6 if r < 1.0 => Some(B::Stone),
        7 if r < 1.0 => Some(B::Water),
        _ => None,
    }
}

/// The four gaps in the middle bowl's rim where its water spills down into the basin.
fn notch(dx: i32, dz: i32) -> bool {
    (dx == 0 && dz.abs() == 3) || (dz == 0 && dx.abs() == 3)
}

/// The fountain's flowing water: the spout's four falls (amount 7 at the spout, 8 falling into the middle bowl) and the
/// bowl's four spills (7 in the notch, 8 falling to the basin). This is exactly the flow's settled shape.
fn falls(dx: i32, dy: i32, dz: i32) -> Option<BlockId> {
    use terrane_core::block::FLOW_BASE;
    let flow = |a: u16| FLOW_BASE + a - 1;
    let ring1 = dx.abs() + dz.abs() == 1;
    match dy {
        7 if ring1 => Some(flow(7)),
        5..=6 if ring1 => Some(flow(8)),
        4 if notch(dx, dz) => Some(flow(7)),
        1..=3 if notch(dx, dz) => Some(flow(8)),
        _ => None,
    }
}

/// A bench seat: a wooden stair with its low front toward the fountain.
fn bench(dx: i32, dz: i32, seed: u64) -> Option<BlockId> {
    let (ax, az) = (dx.abs(), dz.abs());
    let facing = if (3..=4).contains(&ax) && az == 7 {
        if dz > 0 {
            Dir::North
        } else {
            Dir::South
        }
    } else if (3..=4).contains(&az) && ax == 7 {
        if dx > 0 {
            Dir::West
        } else {
            Dir::East
        }
    } else {
        return None;
    };
    let wood = wood_for(terrane_core::terrain::spawn_biome(seed));
    Some(stair_id(
        wood,
        Stair {
            facing,
            half: Half::Bottom,
        },
    ))
}

/// The lamp pillars: a stone wall post two high with a lantern on top, at the inner corner of each quarter bed (next to
/// the axis walk and the ring walk), eight in all.
fn pillar(dx: i32, dz: i32) -> bool {
    let (ax, az) = (dx.abs(), dz.abs());
    (ax == 2 && az == 8) || (ax == 8 && az == 2)
}

/// The side gardens' lantern posts: the four corners of each garden along the avenues.
fn court_post(dx: i32, dz: i32) -> bool {
    let (ax, az) = (dx.abs(), dz.abs());
    let (along, across) = if ax >= az { (ax, az) } else { (az, ax) };
    across == 4 && (along == 16 || along == 19)
}

/// Lanterns on top of the side gardens' walls: every fourth cell round the garden (by angle on the curved walls, by
/// position on the straight ones), never on a corner post (which has its own).
fn wall_lamp(dx: i32, dz: i32) -> bool {
    let (ax, az) = (dx.abs(), dz.abs());
    if court_post(dx, dz) {
        return false;
    }
    let (along, across) = if ax >= az { (ax, az) } else { (az, ax) };
    if across == 4 {
        return false;
    }
    // The curved walls: by the cell's turn round the plaza, every 4 blocks of arc.
    let a = (az as f32).atan2(ax as f32) * rr(dx, dz);
    let _ = along;
    (a.round() as i32).rem_euclid(4) == 0 && across % 2 == 0
}

fn wall_of(seed: u64, dx: i32, dy: i32, dz: i32) -> BlockId {
    let i = ids();
    if rand(seed ^ salt::VILLAGE_ROCK, dx + dy * 11, dz - 7) < 0.3 {
        i.mossy_wall
    } else {
        i.wall
    }
}

/// A planted cell (a bed or garden's turf): a flower most of the time, sometimes a fern or clover, sometimes a low shrub,
/// sometimes bare grass.
pub(super) fn planting(seed: u64, dx: i32, dz: i32, shrubs: bool) -> Option<BlockId> {
    let i = ids();
    let roll = rand(seed ^ salt::VILLAGE_ROCK, dx * 7 + 3, dz * 13 - 1);
    // Flowers come in small drifts, not confetti: the colour is picked per 2 by 2 patch.
    let patch = rand(
        seed ^ salt::VILLAGE_CAIRN,
        dx.div_euclid(2) + 900,
        dz.div_euclid(2),
    );
    if shrubs && roll < 0.12 {
        return Some(leaf_of(seed, dx, dz, 0.5) as BlockId);
    }
    if roll < 0.75 {
        let k = (patch * i.flowers.len() as f32) as usize;
        return Some(i.flowers[k.min(i.flowers.len() - 1)]);
    }
    if roll < 0.88 {
        let k = (patch * i.greens.len() as f32) as usize;
        return Some(i.greens[k.min(i.greens.len() - 1)]);
    }
    None
}

/// A stone wall block, plain or mossy, for the village's other walls.
pub(super) fn wall_block(mossy: bool) -> BlockId {
    if mossy {
        ids().mossy_wall
    } else {
        ids().wall
    }
}

/// Full-detail blocks of the plaza and its gardens, from the ground layer up.
pub fn state(dx: i32, dy: i32, dz: i32, seed: u64) -> Option<BlockId> {
    let r = rr(dx, dz);
    if r > COURT_OUT + 1.0 || !(0..=9).contains(&dy) {
        return None;
    }
    if let Some(f) = falls(dx, dy, dz) {
        return Some(f);
    }
    let i = ids();
    let z = cached_zone(dx, dz, seed)?;
    if dy == 0 {
        return ground_id(z, seed, dx, dz);
    }
    match z {
        Zone::Kerb => match dy {
            1 => Some(i.andesite),
            _ => None,
        },
        Zone::Basin => match dy {
            1..=2 if r < 1.5 => Some(i.stone_brick),
            3 if r < 3.0 => Some(i.andesite),
            4 if r < 1.0 => Some(i.mossy_brick),
            4 if (BOWL_WATER..BOWL_RIM).contains(&r) && !notch(dx, dz) => Some(i.andesite),
            5 if r < 1.0 => Some(i.stone_brick),
            6 if r < 1.0 => Some(i.andesite),
            _ => None,
        },
        Zone::Bed(true) => (dy == 1 && !pillar(dx, dz))
            .then_some(i.brick_slab)
            .or_else(|| lamp(dx, dy, dz, seed)),
        Zone::Bed(false) => {
            if pillar(dx, dz) {
                return lamp(dx, dy, dz, seed);
            }
            // Keep two cells clear round each pillar's lantern, so nothing leafy stands over it.
            let near_lamp = (-2..=2).any(|a| (-2..=2).any(|b| pillar(dx + a, dz + b)));
            (dy == 1)
                .then(|| planting(seed, dx, dz, !near_lamp))
                .flatten()
        }
        Zone::RingWalk | Zone::Paving | Zone::AxisWalk => {
            (dy == 1).then(|| bench(dx, dz, seed)).flatten()
        }
        Zone::Strip => (dy == 1).then(|| planting(seed, dx, dz, false)).flatten(),
        Zone::Court(true) => {
            if court_post(dx, dz) {
                return match dy {
                    1..=2 => Some(wall_of(seed, dx, dy, dz)),
                    3 => Some(lantern_id(Attach::Floor)),
                    _ => None,
                };
            }
            // Lanterns stand on the wall itself, about every four blocks along it, so the gardens light the walks.
            match dy {
                1 => Some(wall_of(seed, dx, dy, dz)),
                2 if wall_lamp(dx, dz) => Some(lantern_id(Attach::Floor)),
                // A pot on the wall top midway between two lanterns.
                2 if wall_pot(dx, dz) => Some(super::pots::pick(seed, dx, dz)),
                _ => None,
            }
        }
        Zone::Court(false) => (dy == 1).then(|| planting(seed, dx, dz, true)).flatten(),
        Zone::Rim => None,
    }
}

/// Wall tops that carry a pot: two cells past a wall lamp along the wall, never on a lamp or post cell.
fn wall_pot(dx: i32, dz: i32) -> bool {
    !wall_lamp(dx, dz)
        && !court_post(dx, dz)
        && wall_lamp(dx + 2, dz)
            | wall_lamp(dx - 2, dz)
            | wall_lamp(dx, dz + 2)
            | wall_lamp(dx, dz - 2)
}

fn lamp(dx: i32, dy: i32, dz: i32, seed: u64) -> Option<BlockId> {
    if !pillar(dx, dz) {
        return None;
    }
    match dy {
        1..=2 => Some(wall_of(seed, dx, dy, dz)),
        3 => Some(lantern_id(Attach::Floor)),
        _ => None,
    }
}

/// The plain block of the plaza column at ground level, or None outside the plaza's own zones.
pub fn surface_b(dx: i32, dz: i32, seed: u64, inside: bool, rim: bool) -> Option<B> {
    zone(dx, dz, seed, inside, rim).map(|z| ground_b(z, seed, dx, dz))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;
    use terrane_core::fluid::{Cells, Fluid};

    struct Grid(HashMap<[i32; 3], BlockId>);
    impl Cells for Grid {
        fn block(&mut self, p: [i32; 3]) -> BlockId {
            if p[1] < 0 {
                return B::Stone as BlockId;
            }
            *self.0.get(&p).unwrap_or(&(B::Air as BlockId))
        }
        fn put(&mut self, p: [i32; 3], b: BlockId) {
            self.0.insert(p, b);
        }
    }

    /// The fountain's water is placed settled: running the flow over every water cell changes nothing.
    #[test]
    fn the_fountain_water_is_already_settled() {
        let seed = 7;
        let mut g = Grid(HashMap::new());
        for x in -8..=8 {
            for z in -8..=8 {
                for y in 0..=11 {
                    let id =
                        state(x, y, z, seed).or_else(|| fountain(x, y, z).map(|b| b as BlockId));
                    if let Some(id) = id {
                        g.0.insert([x, y, z], id);
                    }
                }
            }
        }
        let before = g.0.clone();
        let mut f = Fluid::new();
        for (&p, &b) in before.iter() {
            if terrane_core::block::is_water(b) {
                f.touch(p);
            }
        }
        f.settle(&mut g);
        let air = B::Air as BlockId;
        let mut moved = Vec::new();
        for (p, b) in g.0.iter() {
            if before.get(p).copied().unwrap_or(air) != *b {
                moved.push((*p, *b));
            }
        }
        assert!(moved.is_empty(), "the fountain's water moved: {moved:?}");
        // And it does have running water: the spout and the four spills.
        let flows = before
            .values()
            .filter(|&&b| terrane_core::block::is_flow(b))
            .count();
        assert_eq!(flows, 4 * 3 + 4 * 4);
    }

    #[test]
    fn every_garden_has_walls_lanterns_and_flowers() {
        for seed in [1u64, 7, 2026] {
            for (sx, sz) in [(1, 1), (1, -1), (-1, 1), (-1, -1)] {
                let mut walls = 0;
                let mut flowers = 0;
                let mut lanterns = 0;
                for x in 0..=21 {
                    for z in 0..=21 {
                        let (dx, dz) = (sx * x, sz * z);
                        for dy in 1..=3 {
                            match state(dx, dy, dz, seed) {
                                Some(id) if id == ids().wall || id == ids().mossy_wall => {
                                    walls += 1
                                }
                                Some(id) if ids().flowers.contains(&id) => flowers += 1,
                                Some(id) if id == lantern_id(Attach::Floor) => lanterns += 1,
                                _ => {}
                            }
                        }
                    }
                }
                assert!(walls > 12, "seed {seed} ({sx},{sz}): {walls} wall blocks");
                assert!(flowers > 12, "seed {seed} ({sx},{sz}): {flowers} flowers");
                assert!(
                    lanterns >= 2,
                    "seed {seed} ({sx},{sz}): {lanterns} lanterns"
                );
            }
        }
    }
}
