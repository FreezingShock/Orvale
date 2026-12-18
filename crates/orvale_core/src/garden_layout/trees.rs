//! Trees: giant old oaks along the coast and round the central green, medium oaks, birches, pines in the foothills,
//! fruit trees in the orchards, a tree-lined avenue and copses round the buildings. Found once from the layout, then
//! read by `cell`.
use super::*;
use std::cell::RefCell;
use std::collections::HashMap;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Species {
    /// Giant: 3x3 trunk with flared roots, four limbs, a huge crown.
    OldOak,
    Oak,
    Birch,
    Pine,
    Fruit,
}

#[derive(Clone, Copy, Debug)]
pub(super) struct Tree {
    pub(super) x: i32,
    pub(super) z: i32,
    pub(super) y0: i32,
    pub(super) h: i32,
    pub(super) seed: u64,
    pub(super) species: Species,
}

const GRID: i32 = 16;

/// Giant oaks round the central green (x, z), each with a trunk height.
const CENTRAL_OAKS: [(i32, i32, i32); 6] = [
    (-30, -4, 24),
    (28, -16, 23),
    (-22, 22, 22),
    (24, 20, 25),
    (-6, 34, 22),
    (8, -44, 24),
];

pub(super) struct Forest {
    by_cell: HashMap<(i32, i32), Vec<Tree>>,
    all: Vec<Tree>,
}

/// A low, snowless rock cell at the foot of the mountains, where trees can still root.
fn low_rock(x: i32, z: i32) -> bool {
    column(x, z).is_some_and(|c| {
        c.zone == Zone::Rock
            && c.top < GROUND_Y + 40
            && c.surface != Cell::Block("snow")
            && gentle(x, z, c.top)
    })
}

/// Flat enough for a trunk to stand on solid ground: nothing within 2 blocks is more than a block off.
fn gentle(x: i32, z: i32, top: i32) -> bool {
    [(2, 0), (-2, 0), (0, 2), (0, -2), (1, 1), (-1, -1)]
        .iter()
        .all(|&(dx, dz)| column(x + dx, z + dz).is_some_and(|o| (o.top - top).abs() <= 1))
}

fn allowed(z: Zone) -> bool {
    !matches!(
        z,
        Zone::Pond | Zone::Canal | Zone::Rock | Zone::Plaza | Zone::Building | Zone::Avenue
    )
}

pub(super) fn forest() -> &'static Forest {
    static F: std::sync::OnceLock<Forest> = std::sync::OnceLock::new();
    F.get_or_init(build_forest)
}

fn build_forest() -> Forest {
    let mut all: Vec<Tree> = Vec::new();
    let mut add = |x: i32, z: i32, species: Species, h: i32, seed: u64, all: &mut Vec<Tree>| {
        // Keep the arrival line clear, keep trees at least 4 blocks apart (giants 7).
        if (x - SPAWN[0]).abs() <= 6 && (SPAWN[2] - ARRIVAL_LINE - 4..=SPAWN[2] + 4).contains(&z) {
            return;
        }
        if BUILDINGS.iter().any(|b| dist(x - b.x, z - b.z) < b.r + 4.0) {
            return;
        }
        let gap = if species == Species::OldOak { 7 } else { 4 };
        if all.iter().any(|t| {
            let g = if t.species == Species::OldOak { 7 } else { gap };
            (t.x - x).abs() < g && (t.z - z).abs() < g
        }) {
            return;
        }
        if let Some(c) = column(x, z)
            .filter(|c| {
                // Not buried in a slope: no neighbour more than a block higher.
                [(1, 0), (-1, 0), (0, 1), (0, -1)]
                    .iter()
                    .all(|&(dx, dz)| column(x + dx, z + dz).is_some_and(|o| o.top <= c.top + 1))
            })
            .filter(|c| {
                (1..=3).all(|dy| {
                    let y = c.top + dy;
                    crate::garden_water::footprint(x, z).is_none()
                        && detail_cell(x, y, z)
                            .or_else(|| building_cell(x, y, z))
                            .is_none()
                })
            })
        {
            if allowed(c.zone)
                || (c.zone == Zone::Rock
                    && c.top < GROUND_Y + 40
                    && c.surface != Cell::Block("snow")
                    && gentle(x, z, c.top))
            {
                all.push(Tree {
                    x,
                    z,
                    y0: c.top,
                    h,
                    seed,
                    species,
                });
            }
        }
    };
    // 1. Giants round the central green first, so nothing small crowds them out.
    for (i, &(x, z, h)) in CENTRAL_OAKS.iter().enumerate() {
        add(
            x,
            z,
            Species::OldOak,
            h,
            hash(x, z, 60 + i as u64),
            &mut all,
        );
    }
    // 2. Old-growth oaks along the coast.
    let n = BORDER_HALF / GRID + 1;
    for gi in -n..=n {
        for gj in -n..=n {
            let h = hash(gi, gj, 50);
            if h % 100 >= 85 {
                continue;
            }
            let x = gi * GRID + ((h >> 8) % GRID as u64) as i32;
            let z = gj * GRID + ((h >> 20) % GRID as u64) as i32;
            let inside = R_ISLAND - edge_r(x, z);
            if (7.0..=26.0).contains(&inside) && (zone_at(x, z) == Zone::Wilds || low_rock(x, z)) {
                add(
                    x,
                    z,
                    Species::OldOak,
                    15 + ((h >> 32) % 8) as i32,
                    h,
                    &mut all,
                );
            }
        }
    }
    // 3. The tree-lined avenue: an oak on alternating sides every 9 blocks.
    let mut z = ENTRY[1] - 34;
    let mut side = 1;
    while z > -138 {
        let x = (avenue_x(z) + 5.0 * side as f64).round() as i32;
        let h = hash(x, z, 61);
        add(x, z, Species::Oak, 8 + (h % 4) as i32, h, &mut all);
        side = -side;
        z -= 9;
    }
    // 4. Copses round every building.
    for (bi, b) in BUILDINGS.iter().enumerate() {
        // The great barn at the heart of the island keeps a light copse so it reads from the ground.
        let copse = if b.x == 0 && b.z == -12 { 2 } else { 5 };
        for k in 0..copse {
            let h = hash(bi as i32, k, 62);
            let a = [
                (1, 0),
                (1, 1),
                (0, 1),
                (-1, 1),
                (-1, 0),
                (-1, -1),
                (0, -1),
                (1, -1),
            ][((h >> 4) % 8) as usize];
            let d = b.r as i32 + 5 + ((h >> 12) % 7) as i32;
            let (x, z) = (b.x + a.0 * d, b.z + a.1 * d);
            let species = if h % 3 == 0 {
                Species::Birch
            } else {
                Species::Oak
            };
            add(x, z, species, 7 + ((h >> 20) % 5) as i32, h, &mut all);
        }
    }
    // 5. Scatter on an 8-block jittered grid, by what the ground is.
    let n = BORDER_HALF / 8 + 1;
    for gi in -n..=n {
        for gj in -n..=n {
            let h = hash(gi, gj, 63);
            let x = gi * 8 + ((h >> 8) % 8) as i32;
            let z = gj * 8 + ((h >> 20) % 8) as i32;
            let Some(c) = column(x, z) else { continue };
            let roll = h % 100;
            let hh = 7 + ((h >> 32) % 5) as i32;
            let pick = match c.zone {
                Zone::Wilds => match roll {
                    0..=44 => Some((Species::Oak, hh)),
                    45..=62 => Some((Species::Birch, hh)),
                    _ => None,
                },
                Zone::Rock if c.top < GROUND_Y + 45 && c.surface != Cell::Block("snow") => {
                    match roll {
                        0..=40 => Some((Species::Pine, 11 + ((h >> 32) % 7) as i32)),
                        41..=52 => Some((Species::Birch, hh)),
                        _ => None,
                    }
                }
                Zone::Foothill => match roll {
                    0..=44 => Some((Species::Pine, 11 + ((h >> 32) % 7) as i32)),
                    45..=54 => Some((Species::Birch, hh)),
                    _ => None,
                },
                Zone::OrchardTerrace => {
                    let f = field_at(x, z);
                    match field_kind(f.id, f.seed) {
                        Plot::Orchard if roll < 24 => {
                            Some((Species::Fruit, 4 + (h >> 32) as i32 % 2))
                        }
                        Plot::Meadow if roll < 22 => Some((Species::Oak, hh)),
                        _ => None,
                    }
                }
                Zone::Wildmeadow if roll < 5 => Some((Species::Oak, hh)),
                Zone::Path if matches!(c.surface, Cell::Hook(_)) && roll < 7 => {
                    Some((Species::Oak, hh))
                }
                _ => None,
            };
            if let Some((sp, th)) = pick {
                add(x, z, sp, th, h, &mut all);
            }
        }
    }
    // 6. A denser fill of small trees on the wild coast and mountain skirts, on 5-block cells, where the ground is gentle.
    let n = BORDER_HALF / 5 + 1;
    for gi in -n..=n {
        for gj in -n..=n {
            let h = hash(gi, gj, 64);
            let x = gi * 5 + ((h >> 8) % 5) as i32;
            let z = gj * 5 + ((h >> 20) % 5) as i32;
            let Some(c) = column(x, z) else { continue };
            let wild = matches!(c.zone, Zone::Wilds | Zone::Foothill)
                || (c.zone == Zone::Rock
                    && c.top < GROUND_Y + 40
                    && c.surface != Cell::Block("snow")
                    && gentle(x, z, c.top));
            if !wild || h % 100 >= 55 {
                continue;
            }
            let (sp, th) = match (h >> 32) % 10 {
                0..=4 => (Species::Pine, 9 + ((h >> 40) % 5) as i32),
                5..=7 => (Species::Birch, 6 + ((h >> 40) % 4) as i32),
                _ => (Species::Oak, 6 + ((h >> 40) % 4) as i32),
            };
            add(x, z, sp, th, h, &mut all);
        }
    }
    let mut by_cell: HashMap<(i32, i32), Vec<Tree>> = HashMap::new();
    for t in &all {
        by_cell
            .entry((t.x.div_euclid(GRID), t.z.div_euclid(GRID)))
            .or_default()
            .push(*t);
    }
    Forest { by_cell, all }
}

impl Forest {
    pub(super) fn all(&self) -> &[Tree] {
        &self.all
    }
}

/// The (x, z) of every tree's trunk, sorted.
pub fn tree_positions() -> Vec<[i32; 2]> {
    let mut v: Vec<[i32; 2]> = forest().all().iter().map(|t| [t.x, t.z]).collect();
    v.sort();
    v
}

fn crown(dx: i32, dy: i32, dz: i32, cx: i32, cy: i32, cz: i32, rh: f64, rv: f64) -> bool {
    let (a, b, c) = (
        (dx - cx) as f64 / rh,
        (dy - cy) as f64 / rv,
        (dz - cz) as f64 / rh,
    );
    a * a + b * b + c * c <= 1.0
}

fn leaf_of(t: &Tree, x: i32, y: i32, z: i32, name: &'static str, gaps: u64) -> Option<Cell> {
    let h = hash(x, y * 131 + z, 51 ^ (t.seed & 0xff)) % 100;
    if h < gaps {
        return None;
    }
    Some(Cell::Block(if name == "leaf" && h > 88 {
        "light_leaf"
    } else {
        name
    }))
}

/// A tree's block at an offset from its trunk base (`dy` >= 1), if any.
pub(super) fn tree_block(t: &Tree, dx: i32, dy: i32, dz: i32) -> Option<Cell> {
    let (wx, wz) = (t.x + dx, t.z + dz);
    match t.species {
        Species::OldOak => oak_cell(t, dx, dy, dz, wx, wz),
        Species::Oak => {
            if dx == 0 && dz == 0 && dy <= t.h {
                return Some(Cell::Block("trunk"));
            }
            // Two short limbs just under the crown.
            if dy == t.h - 1 && ((dx.abs() == 1 && dz == 0) || (dz.abs() == 1 && dx == 0)) {
                return Some(Cell::Block("trunk"));
            }
            if crown(dx, dy, dz, 0, t.h + 1, 0, 4.6, 3.6) {
                return leaf_of(t, wx, dy, wz, "leaf", 10);
            }
            None
        }
        Species::Birch => {
            if dx == 0 && dz == 0 && dy <= t.h {
                return Some(Cell::Block("birch"));
            }
            if crown(dx, dy, dz, 0, t.h, 0, 3.3, 3.0) {
                return leaf_of(t, wx, dy, wz, "light_leaf", 14);
            }
            None
        }
        Species::Pine => {
            if dx == 0 && dz == 0 && dy <= t.h + 2 {
                return Some(Cell::Block("trunk"));
            }
            if dy >= 3 && dy <= t.h + 3 {
                let left = (t.h + 3 - dy) as f64;
                let mut r = (left * 3.2 / t.h as f64).round() as i32;
                if dy % 2 == 1 {
                    r -= 1;
                }
                if r >= 1 && dx * dx + dz * dz <= r * r + 1 {
                    return leaf_of(t, wx, dy, wz, "pine_leaf", 6);
                }
            }
            None
        }
        Species::Fruit => {
            if dx == 0 && dz == 0 && dy <= t.h {
                return Some(Cell::Block("trunk"));
            }
            if crown(dx, dy, dz, 0, t.h + 1, 0, 3.1, 2.6) {
                let hh = hash(wx, dy * 131 + wz, 52) % 100;
                if hh < 12 {
                    return None;
                }
                return Some(Cell::Block(if hh > 90 { "autumn_leaf" } else { "leaf" }));
            }
            None
        }
    }
}

/// An old-growth oak: flared roots, a 3x3 trunk, four limbs that bend outward and a wide crown with gaps. The crown
/// grows with the height.
fn oak_cell(t: &Tree, dx: i32, dy: i32, dz: i32, wx: i32, wz: i32) -> Option<Cell> {
    let trunk = Cell::Block("trunk");
    if dy <= 3 && dx.abs() <= 2 && dz.abs() <= 2 && dx.abs() + dz.abs() <= 3 {
        return Some(trunk);
    }
    if dy <= t.h && dx.abs() <= 1 && dz.abs() <= 1 {
        return Some(trunk);
    }
    let big = 3.0 + t.h as f64 * 0.3;
    let small = 2.0 + t.h as f64 * 0.2;
    let mut ends = [(0, 0, 0); 4];
    for (k, (ux, uz)) in [(1, 0), (-1, 0), (0, 1), (0, -1)].into_iter().enumerate() {
        let start = t.h - 6 + (k as i32 * 2 + (t.seed >> (k * 5)) as i32 % 3) % 5;
        let len = 6 + ((t.seed >> (10 + k * 3)) % 3) as i32 + t.h / 10;
        for i in 2..=len {
            if (dx, dy, dz) == (ux * i, start + i / 2, uz * i) {
                return Some(trunk);
            }
        }
        ends[k] = (ux * len, start + len / 2 + 1, uz * len);
    }
    let in_crown = crown(dx, dy, dz, 0, t.h + 2, 0, big, big * 0.66)
        || ends
            .iter()
            .any(|&(ex, ey, ez)| crown(dx, dy, dz, ex, ey + 1, ez, small, small * 0.66));
    if in_crown {
        return leaf_of(t, wx, dy, wz, "leaf", 14);
    }
    None
}

thread_local! {
    /// The trees near the column read last: `cell_in` reads a column's cells one after another.
    static NEAR: RefCell<((i32, i32), Vec<Tree>)> = const { RefCell::new(((i32::MAX, 0), Vec::new())) };
}

pub(super) fn tree_cell(x: i32, y: i32, z: i32) -> Option<Cell> {
    NEAR.with(|n| {
        let mut n = n.borrow_mut();
        if n.0 != (x, z) {
            n.0 = (x, z);
            n.1.clear();
            let (gi, gj) = (x.div_euclid(GRID), z.div_euclid(GRID));
            for di in -1..=1 {
                for dj in -1..=1 {
                    if let Some(v) = forest().by_cell.get(&(gi + di, gj + dj)) {
                        n.1.extend(
                            v.iter()
                                .filter(|t| (x - t.x).abs() <= 16 && (z - t.z).abs() <= 16),
                        );
                    }
                }
            }
        }
        for t in &n.1 {
            let dy = y - t.y0;
            if dy >= 1 && dy <= t.h + 14 {
                if let Some(c) = tree_block(t, x - t.x, dy, z - t.z) {
                    return Some(c);
                }
            }
        }
        None
    })
}
