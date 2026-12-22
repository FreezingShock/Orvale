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
/// 16 compass directions, times 100 (integers, so every machine agrees).
const COS16: [i32; 16] = [
    100, 92, 71, 38, 0, -38, -71, -92, -100, -92, -71, -38, 0, 38, 71, 92,
];
const SIN16: [i32; 16] = [
    0, 38, 71, 92, 100, 92, 71, 38, 0, -38, -71, -92, -100, -92, -71, -38,
];

/// Giant oaks round the central green (x, z), each with a trunk height.
const CENTRAL_OAKS: [(i32, i32, i32); 6] = [
    (-46, -8, 24),
    (46, -18, 23),
    (-44, 30, 22),
    (44, 30, 25),
    (-18, 52, 22),
    (10, -50, 24),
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

/// Radius of an old-growth oak's trunk and roots that must be clear of paths, fields, channels, water and buildings.
pub(super) const OAK_CLEAR: i32 = 9;

/// Whether an old-growth oak may stand at (`x`, `z`): its trunk and root footprint (radius `OAK_CLEAR`) is on open,
/// untended ground, away from paths, fields, channels, water, buildings and the spawn, the great barn and the lamps.
pub(super) fn old_oak_site_ok(x: i32, z: i32) -> bool {
    if dist(x - SPAWN[0], z - SPAWN[2]) < 44.0 {
        return false;
    }
    if BUILDINGS
        .iter()
        .any(|b| dist(x - b.x, z - b.z) < b.r + OAK_CLEAR as f64 + 4.0)
    {
        return false;
    }
    let r2 = OAK_CLEAR * OAK_CLEAR;
    for dx in (-OAK_CLEAR..=OAK_CLEAR).step_by(3) {
        for dz in (-OAK_CLEAR..=OAK_CLEAR).step_by(3) {
            if dx * dx + dz * dz > r2 {
                continue;
            }
            let (px, pz) = (x + dx, z + dz);
            let Some(c) = column(px, pz) else {
                return false;
            };
            let open = matches!(c.zone, Zone::Wilds | Zone::Wildmeadow | Zone::Foothill)
                || (c.zone == Zone::Rock
                    && c.top < GROUND_Y + 40
                    && c.surface != Cell::Block("snow"));
            if !open || crate::garden_water::footprint(px, pz).is_some() {
                return false;
            }
        }
    }
    true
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
        // A huge oak's crown reaches far: keep it off the arrival line and the portal.
        if species == Species::OldOak
            && (x - SPAWN[0]).abs() <= 26
            && (SPAWN[2] - ARRIVAL_LINE - 26..=SPAWN[2] + 26).contains(&z)
        {
            return;
        }
        if BUILDINGS.iter().any(|b| dist(x - b.x, z - b.z) < b.r + 4.0) {
            return;
        }
        // The great barn stands in the open so its roof and porch read from the green (crowns reach 10+ blocks).
        if BUILDINGS
            .iter()
            .any(|b| b.kind == Kind::GreatBarn && dist(x - b.x, z - b.z) < b.r + 12.0)
        {
            return;
        }
        // The Fletcher's Lodge keeps an open yard for its shooting lane (crowns reach 8+ blocks).
        if BUILDINGS
            .iter()
            .any(|b| b.kind == Kind::Fletcher && dist(x - b.x, z - b.z) < b.r + 9.0)
        {
            return;
        }
        // The same open yard round the other trade houses, so no crown buries them (buildings thread, 21 Dec).
        if BUILDINGS.iter().any(|b| {
            matches!(
                b.kind,
                Kind::Study
                | Kind::Weaver
                | Kind::Cookhouse
                | Kind::GrowerHome
                | Kind::Market
                | Kind::Festival
            ) && dist(x - b.x, z - b.z) < b.r + 9.0
        }) {
            return;
        }
        // Reserved feature sites stay clear (`sites`), with room for crowns.
        if sites::site_at(x, z, 4).is_some() {
            return;
        }
        // A trunk, its roots and a low crown never stand on a path (Nate, 21 Dec: paths must stay walkable).
        if (-1..=1).any(|dx| (-1..=1).any(|dz| is_walkway(x + dx, z + dz))) {
            return;
        }
        // The path below the ice ridge looks straight up at its waterfall: no crown stands in that view.
        let (fx, fz) = (x + 10, z + 74);
        let along = (fx * 12 - fz * 42) as f64 / 43.7;
        let across = (fx * 42 + fz * 12) as f64 / 43.7;
        if (0.0..46.0).contains(&along) && across.abs() < 9.0 + 0.1 * along {
            return;
        }
        if species == Species::OldOak && !old_oak_site_ok(x, z) {
            return;
        }
        let gap = if species == Species::OldOak { 7 } else { 4 };
        if all.iter().any(|t| {
            let g = if t.species == Species::OldOak {
                11
            } else {
                gap
            };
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
        // The nearest open spot to the wished-for one (wished-for spots in the fields move out to open ground).
        let mut spot = None;
        'search: for r in (0..=70).step_by(2) {
            for k in 0..16 {
                let (dx, dz) = (r * COS16[k] / 100, r * SIN16[k] / 100);
                if old_oak_site_ok(x + dx, z + dz) && column(x + dx, z + dz).is_some() {
                    spot = Some((x + dx, z + dz));
                    break 'search;
                }
            }
        }
        if let Some((sx, sz)) = spot {
            add(
                sx,
                sz,
                Species::OldOak,
                h,
                hash(sx, sz, 60 + i as u64),
                &mut all,
            );
        }
    }
    // 2. Old-growth oaks along the coast, on a denser jittered grid; the site test keeps them on open ground.
    let cg = 10;
    let n = BORDER_HALF / cg + 1;
    // A second sweep with other hashes fills the gaps the first leaves (a stream across the coast takes a few sites).
    for (gi, gj, salt) in
        (0..2).flat_map(|p| (-n..=n).flat_map(move |gi| (-n..=n).map(move |gj| (gi, gj, 50 + p))))
    {
        {
            let h = hash(gi, gj, salt);
            if h % 100 >= 70 {
                continue;
            }
            let x = gi * cg + ((h >> 8) % cg as u64) as i32;
            let z = gj * cg + ((h >> 20) % cg as u64) as i32;
            let inside = R_ISLAND - edge_r(x, z);
            if (8.0..=34.0).contains(&inside) && (zone_at(x, z) == Zone::Wilds || low_rock(x, z)) {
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

/// The highest estimated leaf top (y) of any tree whose crown can reach (x, z), or `None` when none can. For a camera
/// that must stay out of canopies: crown reach is `h / 2 + 14` blocks sideways and the top is twice the trunk plus 6.
pub fn canopy_top(x: i32, z: i32) -> Option<i32> {
    forest()
        .all()
        .iter()
        .filter(|t| {
            let r = (t.h / 2 + 14) as i64;
            let (dx, dz) = ((t.x - x) as i64, (t.z - z) as i64);
            dx * dx + dz * dz <= r * r
        })
        .map(|t| t.y0 + 2 * t.h + 6)
        .max()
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
        Species::OldOak => old_oak::cell(t.seed, t.h, dx, dy, dz),
        Species::Oak => oak_block(t, dx, dy, dz),
        Species::Birch => birch_block(t, dx, dy, dz),
        Species::Pine => pine_block(t, dx, dy, dz),
        Species::Fruit => fruit_block(t, dx, dy, dz),
    }
}

const DIRS: [(i32, i32); 4] = [(1, 0), (-1, 0), (0, 1), (0, -1)];

/// A tree's own roll number `k`, the same on every machine.
fn tp(t: &Tree, k: u64) -> u64 {
    hash(t.x, t.z, 900 + k * 7919 + (t.seed & 0xffff))
}

/// Roots: up to three arms of wood on the ground round the foot (one or two blocks long, each with a raised block
/// where it leaves the trunk some of the time). They touch the trunk, so nothing floats.
fn root_cell(t: &Tree, dx: i32, dy: i32, dz: i32) -> bool {
    if dy > 2 || (dx == 0 && dz == 0) {
        return false;
    }
    for i in 0..3 {
        let q = tp(t, 10 + i);
        if (q >> 16) % 3 == 0 {
            continue;
        }
        let (ax, az) = DIRS[(q % 4) as usize];
        let len = 1 + ((q >> 8) % 2) as i32;
        for k in 1..=len {
            if dx == ax * k && dz == az * k && dy == 1 {
                return true;
            }
        }
        if dy == 2 && dx == ax && dz == az && (q >> 24) % 2 == 0 {
            return true;
        }
    }
    false
}

/// A medium oak: a main crown and two off-centre lobes, a limb running to each lobe, and roots. Size, lobe place and
/// height come from the tree's own rolls, so no two match.
fn oak_block(t: &Tree, dx: i32, dy: i32, dz: i32) -> Option<Cell> {
    let r = tp(t, 1);
    let rh = 4.0 + (r % 9) as f64 * 0.1;
    let rv = 3.2 + ((r >> 8) % 5) as f64 * 0.1;
    let mut lobes = [(0, 0, 0, 0.0); 2];
    for (i, l) in lobes.iter_mut().enumerate() {
        let q = tp(t, 2 + i as u64);
        let d = ((q + 8 * i as u64) % 16) as usize;
        let off = 2 + ((q >> 8) % 2) as i32;
        *l = (
            COS16[d] * off / 100,
            t.h + ((q >> 16) % 3) as i32,
            SIN16[d] * off / 100,
            2.6 + ((q >> 20) % 6) as f64 * 0.1,
        );
    }
    if dx == 0 && dz == 0 && dy <= t.h || root_cell(t, dx, dy, dz) {
        return Some(Cell::Block("trunk"));
    }
    for &(ox, oy, oz, _) in &lobes {
        let n = ox.abs().max(oz.abs()).max(1);
        for s in 1..=n {
            let y = t.h - 1 + (oy + 1 - t.h) * s / n;
            if dx == ox * s / n && dz == oz * s / n && dy == y {
                return Some(Cell::Block("trunk"));
            }
        }
    }
    let (wx, wz) = (t.x + dx, t.z + dz);
    let mut inside = crown(dx, dy, dz, 0, t.h + 1, 0, rh, rv);
    for &(ox, oy, oz, lr) in &lobes {
        inside |= crown(dx, dy, dz, ox, oy + 1, oz, lr, lr * 0.85);
    }
    if inside {
        return leaf_of(t, wx, dy, wz, "leaf", 10);
    }
    None
}

/// A birch: slim, with roots on some, one or two side twigs with small tufts, an occasional twin stem, and either a
/// tall narrow crown or a rounder one.
fn birch_block(t: &Tree, dx: i32, dy: i32, dz: i32) -> Option<Cell> {
    let r = tp(t, 1);
    let (rh, rv) = if r % 2 == 0 { (2.4, 3.6) } else { (3.0, 3.0) };
    let (wx, wz) = (t.x + dx, t.z + dz);
    let mut crowns: Vec<(i32, i32, i32, f64, f64)> = vec![(0, t.h, 0, rh, rv)];
    if dx == 0 && dz == 0 && dy <= t.h || ((r >> 16) % 2 == 0 && root_cell(t, dx, dy, dz)) {
        return Some(Cell::Block("birch"));
    }
    if (r >> 8) % 4 == 0 {
        let side = if (r >> 12) % 2 == 0 { 1 } else { -1 };
        if dx == side && dz == 0 && dy <= t.h - 2 {
            return Some(Cell::Block("birch"));
        }
        crowns.push((side, t.h - 2, 0, 2.2, 2.4));
    }
    for i in 0..2 {
        let q = tp(t, 2 + i);
        if q % 3 == 0 {
            continue;
        }
        let y = (t.h / 2 + 1 + ((q >> 4) % (t.h as u64 / 2).max(1)) as i32).min(t.h - 1);
        let (ax, az) = DIRS[((q >> 12) % 4) as usize];
        if dx == ax && dz == az && dy == y {
            return Some(Cell::Block("birch"));
        }
        crowns.push((ax, y + 1, az, 1.7, 1.5));
    }
    if crowns
        .iter()
        .any(|&(cx, cy, cz, h, v)| crown(dx, dy, dz, cx, cy, cz, h, v))
    {
        return leaf_of(t, wx, dy, wz, "light_leaf", 14);
    }
    None
}

/// A fruit tree: a short trunk with roots and two limbs, under a crown with an extra lobe.
fn fruit_block(t: &Tree, dx: i32, dy: i32, dz: i32) -> Option<Cell> {
    let r = tp(t, 1);
    let (ax, az) = DIRS[(r % 4) as usize];
    let (wx, wz) = (t.x + dx, t.z + dz);
    if dx == 0 && dz == 0 && dy <= t.h
        || root_cell(t, dx, dy, dz)
        || (dy == t.h - 1 && ((dx == ax && dz == az) || (dx == -ax && dz == -az)))
    {
        return Some(Cell::Block("trunk"));
    }
    let rh = 3.0 + ((r >> 8) % 4) as f64 * 0.15;
    let lobe = (ax * 2, t.h + 1 + ((r >> 16) % 2) as i32, az * 2);
    if crown(dx, dy, dz, 0, t.h + 1, 0, rh, 2.6)
        || crown(dx, dy, dz, lobe.0, lobe.1, lobe.2, 2.2, 2.0)
    {
        let hh = hash(wx, dy * 131 + wz, 52) % 100;
        if hh < 12 {
            return None;
        }
        return Some(Cell::Block(if hh > 90 { "autumn_leaf" } else { "leaf" }));
    }
    None
}

/// A pine: slender, classic or broad, with tiers whose skirts droop, a different wobble for every tier and side, a
/// solid crown from the lowest tier to a capped spire, roots, and dead lower branch stubs with a tuft. All of it is
/// integer or exact arithmetic, so every machine builds the same tree.
fn pine_block(t: &Tree, dx: i32, dy: i32, dz: i32) -> Option<Cell> {
    let r = tp(t, 1);
    let kind = r % 10;
    let maxr = match kind {
        0..=2 => 2.2 + ((r >> 8) % 5) as f64 * 0.1,
        3..=6 => 2.9 + ((r >> 8) % 6) as f64 * 0.1,
        _ => 3.6 + ((r >> 8) % 5) as f64 * 0.1,
    };
    let clear = 2 + ((r >> 16) % 3) as i32;
    let (first, top) = (clear + 1, t.h + 3);
    let period = if kind < 3 { 2 } else { 3 };
    let skirt = 0.6 + ((r >> 24) % 7) as f64 * 0.1;
    if dx == 0 && dz == 0 && dy <= t.h + 2 || root_cell(t, dx, dy, dz) {
        return Some(Cell::Block("trunk"));
    }
    let (wx, wz) = (t.x + dx, t.z + dz);
    // Dead lower branches.
    for i in 0..2 {
        let q = tp(t, 5 + i);
        let y = 2 + (q % (clear as u64 - 1).max(1)) as i32;
        let (ax, az) = DIRS[((q >> 8) % 4) as usize];
        let len = 1 + ((q >> 12) % 2) as i32;
        for k in 1..=len {
            if dx == ax * k && dz == az * k && dy == y {
                return Some(Cell::Block("trunk"));
            }
        }
        if dx == ax * (len + 1) && dz == az * (len + 1) && (dy == y || dy == y + 1) {
            return Some(Cell::Block("pine_leaf"));
        }
    }
    // The radius of the crown at height `y`, and whether it is a tier's skirt layer.
    let layer = |y: i32, ox: i32, oz: i32| -> Option<(f64, bool)> {
        if y < first || y > top {
            return None;
        }
        let frac = (y - first) as f64 / (top - first).max(1) as f64;
        let prof = if kind >= 7 {
            1.0 - 0.7 * frac - 0.3 * frac * frac
        } else {
            1.0 - frac
        };
        let k = (y - first) % period;
        let tier = ((y - first) / period) as u64;
        let jit = (hash(t.x, t.z, 700 + tier + (t.seed & 0xff)) % 70) as f64 / 100.0 - 0.35;
        let oct = u64::from(ox >= 0) + 2 * u64::from(oz >= 0) + 4 * u64::from(ox.abs() > oz.abs());
        let wob = ((hash(t.x, t.z, 800 + tier * 8 + oct + (t.seed & 0xff)) % 100) as f64 - 50.0)
            / 100.0
            * 0.5;
        let mut rr =
            (1.0 + (maxr - 1.0) * prof) * (1.0 - 0.38 * k as f64 / period as f64) + jit + wob;
        if k == 0 {
            rr += skirt;
        }
        Some((rr.max(1.0), k == 0))
    };
    let d = ((dx * dx + dz * dz) as f64).sqrt();
    let drop = |y: i32| 7 + (20 * (top - y).max(0) / (top - first).max(1)) as u64;
    if let Some((rr, _)) = layer(dy, dx, dz) {
        if d <= rr + 0.4 {
            let ragged = d > rr - 0.7 && hash(wx, dy * 131 + wz, 61) % 100 < drop(dy);
            if !ragged {
                return leaf_of(t, wx, dy, wz, "pine_leaf", 0);
            }
        }
    }
    // The skirt of the tier above hangs one block lower at its rim.
    if let Some((rr, true)) = layer(dy + 1, dx, dz) {
        if rr > 2.0 && d > rr - 1.2 && d <= rr + 0.4 {
            return leaf_of(t, wx, dy, wz, "pine_leaf", 0);
        }
    }
    if dx == 0 && dz == 0 && (dy == top + 1 || dy == top + 2) {
        return leaf_of(t, wx, dy, wz, "pine_leaf", 0);
    }
    None
}

/// Blocks a tree may reach sideways from its trunk (`only_old_oaks_reach_far`).
fn reach(species: Species) -> i32 {
    match species {
        Species::OldOak => old_oak::REACH,
        _ => SMALL_REACH,
    }
}

const SMALL_REACH: i32 = 8;

thread_local! {
    /// The trees near the column read last: `cell_in` reads a column's cells one after another.
    static NEAR: RefCell<((i32, i32), Vec<Tree>)> = const { RefCell::new(((i32::MAX, 0), Vec::new())) };
}

/// A tree's blocks, except that a path keeps two blocks of headroom: a low crown or a trunk base over a path is cut
/// into an arch (21 Dec).
pub(super) fn tree_cell(x: i32, y: i32, z: i32) -> Option<Cell> {
    let r = tree_cell_raw(x, y, z)?;
    if let Some(c) = column(x, z) {
        if (y == c.top + 1 || y == c.top + 2) && is_walkway(x, z) {
            return None;
        }
    }
    Some(r)
}

fn tree_cell_raw(x: i32, y: i32, z: i32) -> Option<Cell> {
    NEAR.with(|n| {
        let mut n = n.borrow_mut();
        if n.0 != (x, z) {
            n.0 = (x, z);
            n.1.clear();
            let (gi, gj) = (x.div_euclid(GRID), z.div_euclid(GRID));
            for di in -2..=2 {
                for dj in -2..=2 {
                    if let Some(v) = forest().by_cell.get(&(gi + di, gj + dj)) {
                        n.1.extend(v.iter().filter(|t| {
                            let r = reach(t.species);
                            (x - t.x).abs() <= r && (z - t.z).abs() <= r
                        }));
                    }
                }
            }
        }
        // Wood beats leaves where two trees overlap, so a neighbour's crown never eats a trunk.
        let mut leaf = None;
        for t in &n.1 {
            let dy = y - t.y0;
            if dy >= 1 && dy <= t.h + old_oak::ABOVE {
                match tree_block(t, x - t.x, dy, z - t.z) {
                    Some(Cell::Block(b)) if !b.contains("leaf") => return Some(Cell::Block(b)),
                    Some(c) => leaf = leaf.or(Some(c)),
                    None => {}
                }
            }
        }
        // Roots and trunk reach down to the ground: where the ground falls away from the foot, the footprint of the
        // lowest layer (`dy` 1) continues straight down until it meets terrain, so nothing hangs in the air.
        for t in &n.1 {
            let dy = y - t.y0;
            if (-ROOT_DEPTH..=0).contains(&dy) {
                if let Some(Cell::Block(b)) = tree_block(t, x - t.x, 1, z - t.z) {
                    if !b.contains("leaf") && column(x, z).is_some_and(|c| y > c.top) {
                        return Some(Cell::Block(b));
                    }
                }
            }
        }
        if leaf.is_some() {
            return leaf;
        }
        None
    })
}

/// How far below its base a tree's roots may reach down a slope to find the ground.
const ROOT_DEPTH: i32 = 24;

#[cfg(test)]
mod tests {
    use super::*;

    /// `tree_cell` skips a tree further off than its `reach`, so nothing may grow past it.
    #[test]
    fn only_old_oaks_reach_far() {
        for t in forest().by_cell.values().flatten() {
            if t.species == Species::OldOak {
                continue;
            }
            for dy in 1..=t.h + old_oak::ABOVE {
                for a in -SMALL_REACH - 4..=SMALL_REACH + 4 {
                    for b in SMALL_REACH + 1..=SMALL_REACH + 4 {
                        for (dx, dz) in [(a, b), (a, -b), (b, a), (-b, a)] {
                            let k = tree_block(t, dx, dy, dz);
                            assert_eq!(k, None, "{:?} at {dx},{dy},{dz}", t.species);
                        }
                    }
                }
            }
        }
    }
}
