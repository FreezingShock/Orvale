//! Rivers as a drainage network. The land is sampled at nodes on a jittered grid `NODE` blocks apart. Each node above
//! the sea drains to its steepest lower neighbour, and a node that drains a large enough area of the grid (its
//! upstream count, `acc`) carries a river to the node it drains into. So rivers run downhill, follow the valleys,
//! and tributaries join the main river at a node, at an angle, instead of crossing it. A node with no lower neighbour
//! is a pit: when it drains enough land it holds a lake, which the rivers feeding it step down into.
//!
//! Everything is a pure function of the seed and the node: the memos below only save work, so the result never
//! depends on which chunk asked first. Upstream counts stop at `ACC_CAP`, which bounds the work for a big river.
use crate::{
    noise::{fbm, rand},
    salt,
    terrain::{self, MemoHasher},
    SEA,
};
use std::{cell::RefCell, collections::HashMap, hash::BuildHasherDefault, rc::Rc};

/// Grid spacing of the drainage nodes, in blocks.
pub const NODE: f32 = 32.0;
/// A node draining at least this many nodes (itself included) carries a stream to the node below it.
pub const STREAM_ACC: u16 = 14;
/// From this count up a river is a great river: wide and deep, with a broad valley.
pub const GREAT_ACC: u16 = 110;
/// Upstream counts stop here. A river's width and depth stop growing at this count.
const ACC_CAP: u16 = 220;
/// A pit with no way out draining at least this many nodes holds a lake.
const LAKE_ACC: u16 = 24;
/// A hollow a river spills out of holds a lake on the river when it drains at least this many nodes.
const THROUGH_ACC: u16 = 90;
/// Rivers bend sideways between nodes by up to this share of the segment's length.
const BEND: f32 = 0.12;
/// Points along each segment's curve (one more than its pieces).
const PTS: usize = 9;
/// The cache of segments near a column is kept per square of this many nodes.
const CELL_NODES: i32 = 4;
/// The most a valley widens on high ground, as a multiple of its flat width (`landform::carve_river`).
pub const VALLEY_WIDEN: f32 = 3.0;
/// Valley half-widths on flat ground, smallest stream and largest river.
const VALLEY: (f32, f32) = (20.0, 56.0);
/// Channel half-widths, smallest stream and largest river.
const HALF: (f32, f32) = (1.1, 8.0);
/// Water depth on the channel, smallest stream and largest river. Under 1.5 is a ford you can walk across.
const DEPTH: (f32, f32) = (0.7, 4.0);

type Memo<V> = HashMap<(i32, i32, u64), V, BuildHasherDefault<MemoHasher>>;
/// Memo entries kept per thread before a memo starts over. Clearing changes speed, never results.
const MEMO_MAX: usize = 1 << 17;

#[derive(Clone, Copy, PartialEq, Debug)]
enum Down {
    Sea,
    Pit,
    To(i32, i32),
}

/// A cached square: its key (cell x, cell z, seed) and the square.
type CachedCell = Option<((i32, i32, u64), Rc<Cell>)>;

#[derive(Default)]
struct Memos {
    node: Memo<(f32, f32, f32)>,
    slope: Memo<Down>,
    terminal: Memo<Down>,
    down: Memo<Down>,
    acc: Memo<u16>,
    level: Memo<f32>,
    features: Memo<Rc<Features>>,
    cells: Memo<Rc<Cell>>,
    /// The two squares asked for last, newest first: a river and a lake ask about nearby points in turn.
    last: [CachedCell; 2],
}

thread_local! {
    static MEMOS: RefCell<Memos> = RefCell::new(Memos::default());
}

fn remember<V: Copy>(map: &mut Memo<V>, key: (i32, i32, u64), v: V) -> V {
    if map.len() >= MEMO_MAX {
        map.clear();
    }
    map.insert(key, v);
    v
}

/// The position and coarse ground height of node (i, j).
fn node(seed: u64, i: i32, j: i32) -> (f32, f32, f32) {
    let key = (i, j, seed);
    if let Some(v) = MEMOS.with(|m| m.borrow().node.get(&key).copied()) {
        return v;
    }
    let x = (i as f32 + 0.15 + 0.7 * rand(seed ^ salt::RIVER_NODE, i, j)) * NODE;
    let z = (j as f32 + 0.15 + 0.7 * rand(seed ^ salt::RIVER_NODE ^ 1, i, j)) * NODE;
    let h = terrain::drain_height(seed, x, z);
    MEMOS.with(|m| remember(&mut m.borrow_mut().node, key, (x, z, h)))
}

const AROUND: [(i32, i32); 8] = [
    (1, 0),
    (1, 1),
    (0, 1),
    (-1, 1),
    (-1, 0),
    (-1, -1),
    (0, -1),
    (1, -1),
];

/// Where node (i, j) drains downhill: into the sea, nowhere (a pit), or to its steepest lower neighbour.
fn slope_down(seed: u64, i: i32, j: i32) -> Down {
    let key = (i, j, seed);
    if let Some(v) = MEMOS.with(|m| m.borrow().slope.get(&key).copied()) {
        return v;
    }
    let (x, z, h) = node(seed, i, j);
    let d = if h <= SEA as f32 {
        Down::Sea
    } else {
        let mut best = (0.0f32, Down::Pit);
        for (di, dj) in AROUND {
            let (nx, nz, nh) = node(seed, i + di, j + dj);
            if nh < h {
                let slope = (h - nh) / ((nx - x).powi(2) + (nz - z).powi(2)).sqrt();
                if slope > best.0 {
                    best = (slope, Down::To(i + di, j + dj));
                }
            }
        }
        best.1
    };
    MEMOS.with(|m| remember(&mut m.borrow_mut().slope, key, d))
}

/// Where the downhill path from node (i, j) ends: `Sea`, or `To` the pit it stops in.
fn terminal(seed: u64, i: i32, j: i32) -> Down {
    let key = (i, j, seed);
    if let Some(v) = MEMOS.with(|m| m.borrow().terminal.get(&key).copied()) {
        return v;
    }
    let mut path = vec![(i, j)];
    let end = loop {
        let (ci, cj) = *path.last().unwrap_or(&(i, j));
        match slope_down(seed, ci, cj) {
            Down::Sea => break Down::Sea,
            Down::Pit => break Down::To(ci, cj),
            Down::To(ni, nj) => {
                if let Some(v) = MEMOS.with(|m| m.borrow().terminal.get(&(ni, nj, seed)).copied()) {
                    break v;
                }
                path.push((ni, nj));
            }
        }
    };
    MEMOS.with(|m| {
        let mut m = m.borrow_mut();
        for &(pi, pj) in &path {
            remember(&mut m.terminal, (pi, pj, seed), end);
        }
    });
    end
}

/// Where node (i, j) drains: downhill (`slope_down`), or, from a shallow pit, over its lowest rim neighbour whose
/// downhill path reaches the sea or a lower pit, as water fills a hollow and spills out. Every spill ends lower than
/// the pit it leaves, so the network never loops. A pit with no such neighbour stays a pit and holds a lake.
fn down(seed: u64, i: i32, j: i32) -> Down {
    let key = (i, j, seed);
    if let Some(v) = MEMOS.with(|m| m.borrow().down.get(&key).copied()) {
        return v;
    }
    let mut d = slope_down(seed, i, j);
    if d == Down::Pit {
        let h = node(seed, i, j).2;
        let mut rim: Vec<(f32, i32, i32)> = AROUND
            .iter()
            .map(|&(di, dj)| (node(seed, i + di, j + dj).2, i + di, j + dj))
            .collect();
        rim.sort_by(|a, b| a.0.total_cmp(&b.0));
        for (_, qi, qj) in rim {
            let ok = match terminal(seed, qi, qj) {
                Down::Sea => true,
                Down::To(pi, pj) => (pi, pj) != (i, j) && node(seed, pi, pj).2 < h,
                Down::Pit => false,
            };
            if ok {
                d = Down::To(qi, qj);
                break;
            }
        }
    }
    MEMOS.with(|m| remember(&mut m.borrow_mut().down, key, d))
}

/// How many nodes drain through node (i, j), itself included, up to `ACC_CAP`.
fn acc(seed: u64, i: i32, j: i32) -> u16 {
    let key = (i, j, seed);
    if let Some(v) = MEMOS.with(|m| m.borrow().acc.get(&key).copied()) {
        return v;
    }
    let mut total = 1u16;
    if down(seed, i, j) != Down::Sea {
        for (di, dj) in AROUND {
            if down(seed, i + di, j + dj) == Down::To(i, j) {
                total = total.saturating_add(acc(seed, i + di, j + dj));
                if total >= ACC_CAP {
                    total = ACC_CAP;
                    break;
                }
            }
        }
    }
    MEMOS.with(|m| remember(&mut m.borrow_mut().acc, key, total))
}

/// The water level the land at height `h` holds a river at: well under the land in the hills, the sea's at the coast.
fn level_for(h: f32) -> f32 {
    SEA as f32 + (0.6 * (h - SEA as f32) - 3.0).max(0.0)
}

/// Blocks a river may stand over the sea per node of drainage between it and the sea (`sea_cap`).
const MOUTH_GRADE: f32 = 0.1;
/// Drainage steps from the sea within which a river's level is capped (`sea_cap`).
const MOUTH_HOPS: u32 = 32;

/// The highest level node (i, j) may hold so the river reaches the sea at the sea's level: `MOUTH_GRADE` blocks per
/// drainage step between the node and the sea, for the last `MOUTH_HOPS` steps. A node further off, or draining into
/// a pit, is not capped.
fn sea_cap(seed: u64, i: i32, j: i32) -> f32 {
    let mut cur = (i, j);
    for hops in 0..=MOUTH_HOPS {
        match down(seed, cur.0, cur.1) {
            Down::Sea => return SEA as f32 + MOUTH_GRADE * hops as f32,
            Down::Pit => return f32::MAX,
            Down::To(ni, nj) => cur = (ni, nj),
        }
    }
    f32::MAX
}

/// The water level at node (i, j): its own (`level_for`), but never under the level below it, so water never runs
/// uphill. A pit's level is its lake's (`pit_level`).
fn level(seed: u64, i: i32, j: i32) -> f32 {
    let key = (i, j, seed);
    if let Some(v) = MEMOS.with(|m| m.borrow().level.get(&key).copied()) {
        return v;
    }
    // Walk down to the first node whose level is known (or the sea or a pit), then fill the path back up.
    let mut path = vec![(i, j)];
    let mut base = loop {
        let (ci, cj) = *path.last().unwrap_or(&(i, j));
        match down(seed, ci, cj) {
            Down::Sea => break SEA as f32,
            Down::Pit => break pit_level(seed, ci, cj),
            Down::To(ni, nj) => {
                if let Some(v) = MEMOS.with(|m| m.borrow().level.get(&(ni, nj, seed)).copied()) {
                    break v;
                }
                path.push((ni, nj));
            }
        }
    };
    for &(pi, pj) in path.iter().rev() {
        let own = level_for(node(seed, pi, pj).2).min(sea_cap(seed, pi, pj));
        let pit = matches!(down(seed, pi, pj), Down::Pit);
        base = if pit { base } else { own.max(base) };
        MEMOS.with(|m| remember(&mut m.borrow_mut().level, (pi, pj, seed), base));
    }
    base
}

/// A pit's lake level: under the lowest of its neighbours (where the lake would spill), and never under what the
/// pit's own height gives.
fn pit_level(seed: u64, i: i32, j: i32) -> f32 {
    let h = node(seed, i, j).2;
    // A pit beside the sea is the sea's own basin: its water is the sea's level, not a lake a block or two over it.
    if AROUND
        .iter()
        .any(|&(di, dj)| node(seed, i + di, j + dj).2 <= SEA as f32)
    {
        return SEA as f32;
    }
    let rim = AROUND
        .iter()
        .map(|&(di, dj)| node(seed, i + di, j + dj).2)
        .fold(f32::MAX, f32::min);
    level_for(h).max(rim - 2.5).min(h + 2.0).max(SEA as f32)
}

/// The main river flowing into node (i, j): the upstream neighbour draining the most, if any carries a river.
fn main_upstream(seed: u64, i: i32, j: i32) -> Option<(i32, i32)> {
    let mut best: Option<(u16, i32, i32)> = None;
    for (di, dj) in AROUND {
        let (ui, uj) = (i + di, j + dj);
        if down(seed, ui, uj) == Down::To(i, j) {
            let a = acc(seed, ui, uj);
            if a >= STREAM_ACC && best.is_none_or(|b| a > b.0) {
                best = Some((a, ui, uj));
            }
        }
    }
    best.map(|b| (b.1, b.2))
}

/// Whether node (i, j) is a closed pit that holds a lake.
fn lake_here(seed: u64, i: i32, j: i32, acc: u16) -> bool {
    acc >= LAKE_ACC && down(seed, i, j) == Down::Pit && node(seed, i, j).2 > SEA as f32 + 1.0
}

/// One stretch of river from a node to the node it drains into, bent into a soft curve.
#[derive(Clone, Debug)]
struct Seg {
    pts: [(f32, f32); PTS],
    level: (f32, f32),
    half: (f32, f32),
    depth: (f32, f32),
    valley: (f32, f32),
    great: bool,
    /// Bounding box of the points, grown by how far the river can shape the land.
    bbox: (f32, f32, f32, f32),
}

/// A lake in a pit.
#[derive(Clone, Copy, Debug)]
struct PitLake {
    x: f32,
    z: f32,
    r: f32,
    level: f32,
    roll: f32,
}

/// What one node carries: the river segment to the node below it, and a lake.
#[derive(Default)]
struct Features {
    seg: Option<Seg>,
    lake: Option<PitLake>,
}

/// The river and lake of node (i, j), memoized.
fn features(seed: u64, i: i32, j: i32) -> Rc<Features> {
    let key = (i, j, seed);
    if let Some(f) = MEMOS.with(|m| m.borrow().features.get(&key).cloned()) {
        return f;
    }
    let a = acc(seed, i, j);
    let mut f = Features::default();
    if let Down::To(ni, nj) = down(seed, i, j) {
        if a >= STREAM_ACC {
            f.seg = Some(segment(seed, i, j, ni, nj));
        }
        // A hollow the river spills out of holds a lake on the river.
        if a >= THROUGH_ACC && slope_down(seed, i, j) == Down::Pit {
            let (x, z, _) = node(seed, i, j);
            f.lake = Some(PitLake {
                x,
                z,
                r: (8.0 + 3.0 * (a as f32).sqrt()).min(48.0),
                level: level(seed, i, j),
                roll: rand(seed ^ salt::LAKE, i, j),
            });
        }
    } else if lake_here(seed, i, j, a) {
        let (x, z, _) = node(seed, i, j);
        f.lake = Some(PitLake {
            x,
            z,
            r: (10.0 + 4.0 * (a as f32).sqrt()).min(56.0),
            level: level(seed, i, j),
            roll: rand(seed ^ salt::LAKE, i, j),
        });
    }
    let f = Rc::new(f);
    MEMOS.with(|m| {
        let mut m = m.borrow_mut();
        if m.features.len() >= MEMO_MAX {
            m.features.clear();
        }
        m.features.insert(key, f.clone());
    });
    f
}

/// Everything near one square of `CELL_NODES` by `CELL_NODES` nodes.
#[derive(Default)]
struct Cell {
    segs: Vec<Seg>,
    lakes: Vec<PitLake>,
}

/// 0..=1 along the size range for an upstream count.
fn size(acc: u16) -> f32 {
    ((acc.saturating_sub(STREAM_ACC)) as f32 / (ACC_CAP - STREAM_ACC) as f32)
        .clamp(0.0, 1.0)
        .sqrt()
}

fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

fn segment(seed: u64, i: i32, j: i32, ni: i32, nj: i32) -> Seg {
    let (ax, az, _) = node(seed, i, j);
    let (bx, bz, _) = node(seed, ni, nj);
    let (s0, s1) = (
        size(acc(seed, i, j)),
        size(acc(seed, ni, nj).max(acc(seed, i, j))),
    );
    let (dx, dz) = (bx - ax, bz - az);
    let len = (dx * dx + dz * dz).sqrt().max(1e-3);
    let (nx, nz) = (-dz / len, dx / len);
    let bend = (rand(seed ^ salt::RIVER_BEND, i, j) - 0.5) * 2.0 * BEND * len;
    // A smooth curve through the river's nodes (a Hermite spline): the tangent at each end points from the node
    // before it to the node after it on the main stem, so the river turns gently at a node instead of kinking.
    let (ux, uz) = main_upstream(seed, i, j).map_or((ax - dx, az - dz), |(ui, uj)| {
        let (x, z, _) = node(seed, ui, uj);
        (x, z)
    });
    let (wx, wz) = match down(seed, ni, nj) {
        Down::To(wi, wj) => {
            let (x, z, _) = node(seed, wi, wj);
            (x, z)
        }
        _ => (bx + dx, bz + dz),
    };
    let (tax, taz) = ((bx - ux) * 0.5, (bz - uz) * 0.5);
    let (tbx, tbz) = ((wx - ax) * 0.5, (wz - az) * 0.5);
    let mut pts = [(0.0, 0.0); PTS];
    for (k, p) in pts.iter_mut().enumerate() {
        let t = k as f32 / (PTS - 1) as f32;
        let (t2, t3) = (t * t, t * t * t);
        let (h00, h10, h01, h11) = (
            2.0 * t3 - 3.0 * t2 + 1.0,
            t3 - 2.0 * t2 + t,
            -2.0 * t3 + 3.0 * t2,
            t3 - t2,
        );
        let b = bend * (std::f32::consts::PI * t).sin();
        *p = (
            h00 * ax + h10 * tax + h01 * bx + h11 * tbx + nx * b,
            h00 * az + h10 * taz + h01 * bz + h11 * tbz + nz * b,
        );
    }
    let half = (lerp(HALF.0, HALF.1, s0), lerp(HALF.0, HALF.1, s1));
    let valley = (lerp(VALLEY.0, VALLEY.1, s0), lerp(VALLEY.0, VALLEY.1, s1));
    let reach = half.1 * 5.0 + valley.1 * VALLEY_WIDEN;
    let mut bbox = (f32::MAX, f32::MAX, f32::MIN, f32::MIN);
    for &(x, z) in &pts {
        bbox = (bbox.0.min(x), bbox.1.min(z), bbox.2.max(x), bbox.3.max(z));
    }
    Seg {
        pts,
        level: (level(seed, i, j), level(seed, ni, nj)),
        half,
        depth: (lerp(DEPTH.0, DEPTH.1, s0), lerp(DEPTH.0, DEPTH.1, s1)),
        valley,
        great: acc(seed, ni, nj) >= GREAT_ACC,
        bbox: (
            bbox.0 - reach,
            bbox.1 - reach,
            bbox.2 + reach,
            bbox.3 + reach,
        ),
    }
}

/// The segments and lakes that can reach square (ci, cj).
fn cell(seed: u64, ci: i32, cj: i32) -> Rc<Cell> {
    let key = (ci, cj, seed);
    let hit = MEMOS.with(|m| {
        let m = m.borrow();
        for (k, c) in m.last.iter().flatten() {
            if *k == key {
                return Some((c.clone(), false));
            }
        }
        m.cells.get(&key).map(|c| (c.clone(), true))
    });
    if let Some((c, promote)) = hit {
        if promote {
            MEMOS.with(|m| {
                let mut m = m.borrow_mut();
                m.last[1] = m.last[0].take();
                m.last[0] = Some((key, c.clone()));
            });
        }
        return c;
    }
    let side = CELL_NODES as f32 * NODE;
    let (x0, z0) = (ci as f32 * side, cj as f32 * side);
    let (x1, z1) = (x0 + side, z0 + side);
    let max_reach = HALF.1 * 5.0 + VALLEY.1 * VALLEY_WIDEN + NODE * (1.0 + BEND);
    let pad = (max_reach / NODE).ceil() as i32 + 1;
    let mut out = Cell::default();
    for j in cj * CELL_NODES - pad..(cj + 1) * CELL_NODES + pad {
        for i in ci * CELL_NODES - pad..(ci + 1) * CELL_NODES + pad {
            let f = features(seed, i, j);
            if let Some(s) = &f.seg {
                let b = s.bbox;
                if b.0 <= x1 && b.2 >= x0 && b.1 <= z1 && b.3 >= z0 {
                    out.segs.push(s.clone());
                }
            }
            if let Some(l) = f.lake {
                let reach = l.r * 1.4;
                if l.x + reach >= x0 && l.x - reach <= x1 && l.z + reach >= z0 && l.z - reach <= z1
                {
                    out.lakes.push(l);
                }
            }
        }
    }
    let c = Rc::new(out);
    MEMOS.with(|m| {
        let mut m = m.borrow_mut();
        if m.cells.len() >= MEMO_MAX / 64 {
            m.cells.clear();
        }
        m.cells.insert(key, c.clone());
        m.last[1] = m.last[0].take();
        m.last[0] = Some((key, c.clone()));
    });
    c
}

/// The nearest river to a point, for one class.
#[derive(Clone, Copy, Debug)]
pub struct Near {
    /// Distance from the middle line, in blocks.
    pub d: f32,
    pub half: f32,
    pub depth: f32,
    pub valley: f32,
    pub level: f32,
    /// The way the water runs at the nearest point of the middle line: a unit vector in x and z, downstream.
    pub dir: (f32, f32),
}

/// Distance from (x, z) to a segment's middle line, where along it (0..=1) the nearest point lies, and the unit
/// direction of the line there (segments run downstream, from a node to the node it drains into).
fn seg_distance(s: &Seg, x: f32, z: f32) -> (f32, f32, (f32, f32)) {
    let mut best = (f32::MAX, 0.0);
    let mut dir = (1.0, 0.0);
    for k in 0..PTS - 1 {
        let (ax, az) = s.pts[k];
        let (bx, bz) = s.pts[k + 1];
        let (dx, dz) = (bx - ax, bz - az);
        let l2 = (dx * dx + dz * dz).max(1e-6);
        let u = (((x - ax) * dx + (z - az) * dz) / l2).clamp(0.0, 1.0);
        let (px, pz) = (ax + dx * u, az + dz * u);
        let d2 = (x - px).powi(2) + (z - pz).powi(2);
        if d2 < best.0 {
            best = (d2, (k as f32 + u) / (PTS - 1) as f32);
            let l = l2.sqrt();
            dir = (dx / l, dz / l);
        }
    }
    (best.0.sqrt(), best.1, dir)
}

/// The nearest great river and the nearest stream to warped point (x, z), each `None` when none is near enough
/// to shape the land.
pub fn nearest(seed: u64, x: f32, z: f32) -> [Option<Near>; 2] {
    let side = CELL_NODES as f32 * NODE;
    let c = cell(seed, (x / side).floor() as i32, (z / side).floor() as i32);
    let mut out: [Option<Near>; 2] = [None, None];
    for s in &c.segs {
        let b = s.bbox;
        if x < b.0 || x > b.2 || z < b.1 || z > b.3 {
            continue;
        }
        let (d, t, dir) = seg_distance(s, x, z);
        let half = lerp(s.half.0, s.half.1, t);
        let slot = if s.great { 0 } else { 1 };
        let better = out[slot].is_none_or(|o| d - half < o.d - o.half);
        if better {
            out[slot] = Some(Near {
                d,
                half,
                depth: lerp(s.depth.0, s.depth.1, t),
                valley: lerp(s.valley.0, s.valley.1, t),
                level: lerp(s.level.0, s.level.1, t),
                dir,
            });
        }
    }
    out
}

/// The strongest pit lake at (x, z): its strength (0..=1), centre, radius and water level, and the roll that says
/// whether it exists (`terrain::lake_allowed`).
pub fn pit_lake(
    seed: u64,
    x: f32,
    z: f32,
    allowed: &dyn Fn(f32, f32, f32) -> bool,
) -> Option<(f32, f32, f32, f32, f32)> {
    let side = CELL_NODES as f32 * NODE;
    let c = cell(seed, (x / side).floor() as i32, (z / side).floor() as i32);
    let mut best: Option<(f32, f32, f32, f32, f32)> = None;
    let mut warp: Option<f32> = None;
    for l in &c.lakes {
        let (dx, dz) = (x - l.x, z - l.z);
        if dx.abs() > l.r * 1.4 || dz.abs() > l.r * 1.4 {
            continue;
        }
        let w =
            *warp.get_or_insert_with(|| fbm(seed ^ salt::LAKE_WARP, x * 0.028, z * 0.028, 2) - 0.5);
        let d = (dx * dx + dz * dz).sqrt() / l.r + w * 0.5;
        if d < 1.0 {
            let strength = crate::noise::smoothstep(1.0, 0.3, d);
            if best.is_none_or(|b| strength > b.0) && allowed(l.x, l.z, l.roll) {
                best = Some((strength, l.x, l.z, l.r, l.level));
            }
        }
    }
    best
}
