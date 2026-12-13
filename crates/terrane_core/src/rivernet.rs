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
/// A node draining at least this many nodes (itself included) carves a dry gully down to the node below it: the
/// small side valleys between the ridges, with no water in them.
pub const GULLY_ACC: u16 = 4;
/// A node draining at least this many nodes (itself included) carries a stream to the node below it.
pub const STREAM_ACC: u16 = 12;
/// From this count up a river is a great river: wide and deep, with a broad valley.
pub const GREAT_ACC: u16 = 110;
/// Upstream counts stop here. A river's width and depth stop growing at this count.
const ACC_CAP: u16 = 220;
/// A pit with no way out draining at least this many nodes holds a lake.
const LAKE_ACC: u16 = 24;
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
/// Graded slope of a river bed, blocks per block, for a river draining one node: the stream-power law of real rivers
/// (slope falls with the square root of the area drained), so a big river runs nearly flat and a stream in the hills
/// runs steep. `graded_slope` clamps it to `SLOPE_RANGE`.
const SLOPE_K: f32 = 0.32;
const SLOPE_RANGE: (f32, f32) = (0.015, 0.2);
/// A river's water stands at least this far under the ground of its node, so it always lies in a valley of its own.
const MIN_INCISION: f32 = 2.5;
/// The deepest valley anywhere, in blocks (dry gorges in mountains).
const CAP_MAX: f32 = 60.0;

/// Water depth on the channel, smallest stream and largest river (the middle line holds about 1.6x this).
const DEPTH: (f32, f32) = (1.4, 6.0);

type Memo<V> = HashMap<(i32, i32, u64), V, BuildHasherDefault<MemoHasher>>;
/// A pit's spill: the outlet node, the pass height and how many nodes the flood visited.
type Spill = ((i32, i32), f32, u16);
/// A pit in a block and the node it spills into.
type PitJump = ((i32, i32), (i32, i32));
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
    site: Memo<Site>,
    spill: Memo<Option<Spill>>,
    wet: Memo<bool>,
    pits: Memo<Rc<Vec<PitJump>>>,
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

/// What the land around a node lets a valley be: how deep it may cut under the node's ground (`cap`), how steep its
/// walls stand (`wall`, blocks of rise per block), and how open the country is (`flat`: 1 on the lowland, 0 up high),
/// which widens a river's flood plain.
#[derive(Clone, Copy, Debug)]
struct Site {
    cap: f32,
    wall: f32,
    flat: f32,
    mountains: f32,
}

/// The valley character at node (i, j): open, shallow valleys on the lowland, 15 to 35 blocks deep in the hills and
/// mountains with walls you can climb, and gorges up to `CAP_MAX` deep with cliff walls in dry high country.
fn site(seed: u64, i: i32, j: i32) -> Site {
    let key = (i, j, seed);
    if let Some(v) = MEMOS.with(|m| m.borrow().site.get(&key).copied()) {
        return v;
    }
    let (x, z, h) = node(seed, i, j);
    let mountains = terrain::base_parts(seed, x, z).mountains;
    let arid = crate::landform::styles(crate::landform::climate(seed, x, z)).arid;
    let alt = crate::noise::smoothstep(SEA as f32 + 4.0, SEA as f32 + 40.0, h);
    let cap = (4.0 + 14.0 * alt + 18.0 * mountains + 26.0 * arid * alt).min(CAP_MAX);
    let wall = WALL_MIN + 0.3 * mountains + 1.8 * arid * alt;
    let v = Site {
        cap,
        wall,
        flat: 1.0 - alt,
        mountains,
    };
    MEMOS.with(|m| remember(&mut m.borrow_mut().site, key, v))
}

/// The graded bed slope for a river draining `acc` nodes (`SLOPE_K`).
fn graded_slope(acc: u16) -> f32 {
    (SLOPE_K / (acc as f32).sqrt()).clamp(SLOPE_RANGE.0, SLOPE_RANGE.1)
}

/// How deep the valley at node (i, j) may cut under its ground: the site's cap, smaller for a small gully (a valley
/// starts shallow at its head) and for a stream than for a great river.
fn cap_at(seed: u64, i: i32, j: i32, acc: u16) -> f32 {
    let head = ((acc.saturating_sub(GULLY_ACC) as f32 + 1.0) / 8.0).clamp(0.15, 1.0);
    site(seed, i, j).cap * head * (0.6 + 0.4 * size(acc))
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

/// Where node (i, j) drains: downhill (`slope_down`), or, from a pit, out over the lowest pass of its hollow
/// (`spill`), as water fills a hollow and runs over the rim. A river leaving a pit cuts down through the rim
/// (its valley is carved to the graded bed), and where that cut would be too deep the hollow holds a lake up to the
/// pass instead (`graded_level`). A pit with no pass within reach stays a pit and holds a lake.
fn down(seed: u64, i: i32, j: i32) -> Down {
    let key = (i, j, seed);
    if let Some(v) = MEMOS.with(|m| m.borrow().down.get(&key).copied()) {
        return v;
    }
    let mut d = slope_down(seed, i, j);
    if d == Down::Pit {
        if let Some(((oi, oj), _, _)) = spill(seed, i, j) {
            d = Down::To(oi, oj);
        }
    }
    MEMOS.with(|m| remember(&mut m.borrow_mut().down, key, d))
}

/// A pit's way out is searched within this many nodes of it (each way). Further passes leave it a closed lake.
const SPILL_REACH: i32 = 8;
/// Nodes a pit's search may visit before giving up.
const SPILL_VISITS: usize = 320;

/// Whether pit `a` sits lower than pit `b`: by height, then by position, so two pits are never equal and the spills
/// between pits always run downward: the network never loops.
fn lower(seed: u64, a: (i32, i32), b: (i32, i32)) -> bool {
    let (ha, hb) = (node(seed, a.0, a.1).2, node(seed, b.0, b.1).2);
    ha < hb || (ha == hb && a < b)
}

/// The way out of pit (i, j): the first node, filling the hollow from its floor up (a priority flood, lowest water
/// first), whose own downhill path leaves the hollow for the sea or for a lower pit, and the water level the hollow
/// fills to before it spills there (the highest ground on the way). `None` when no such node lies within
/// `SPILL_REACH`. The third value is how many nodes the hollow held before it spilled: its size.
fn spill(seed: u64, i: i32, j: i32) -> Option<((i32, i32), f32, u16)> {
    let key = (i, j, seed);
    if let Some(v) = MEMOS.with(|m| m.borrow().spill.get(&key).copied()) {
        return v;
    }
    use std::cmp::Reverse;
    use std::collections::BinaryHeap;
    let q = |w: f32| (w * 1024.0) as i64;
    let mut heap = BinaryHeap::new();
    let mut seen: HashMap<(i32, i32), (), BuildHasherDefault<MemoHasher>> = HashMap::default();
    let h0 = node(seed, i, j).2;
    heap.push(Reverse((q(h0), i, j, h0.to_bits())));
    seen.insert((i, j), ());
    let mut out = None;
    let mut visits = 0;
    while let Some(Reverse((_, ci, cj, wb))) = heap.pop() {
        let w = f32::from_bits(wb);
        if (ci, cj) != (i, j) {
            let ok = match terminal(seed, ci, cj) {
                Down::Sea => true,
                Down::To(pi, pj) => (pi, pj) != (i, j) && lower(seed, (pi, pj), (i, j)),
                Down::Pit => false,
            };
            if ok {
                out = Some(((ci, cj), w, visits as u16));
                break;
            }
        }
        visits += 1;
        if visits > SPILL_VISITS {
            break;
        }
        for (di, dj) in AROUND {
            let (ni, nj) = (ci + di, cj + dj);
            if (ni - i).abs() > SPILL_REACH
                || (nj - j).abs() > SPILL_REACH
                || seen.contains_key(&(ni, nj))
            {
                continue;
            }
            seen.insert((ni, nj), ());
            let nw = w.max(node(seed, ni, nj).2);
            heap.push(Reverse((q(nw), ni, nj, nw.to_bits())));
        }
    }
    MEMOS.with(|m| remember(&mut m.borrow_mut().spill, key, out))
}

/// Side of the squares of nodes whose pits are listed together (`jumpers`).
const PIT_BLOCK: i32 = 8;

/// The pits in square (bi, bj) of `PIT_BLOCK` nodes that spill to a node more than one step away, with that node.
fn pit_block(seed: u64, bi: i32, bj: i32) -> Rc<Vec<PitJump>> {
    let key = (bi, bj, seed);
    if let Some(v) = MEMOS.with(|m| m.borrow().pits.get(&key).cloned()) {
        return v;
    }
    let mut v = Vec::new();
    for j in bj * PIT_BLOCK..(bj + 1) * PIT_BLOCK {
        for i in bi * PIT_BLOCK..(bi + 1) * PIT_BLOCK {
            if slope_down(seed, i, j) != Down::Pit {
                continue;
            }
            if let Down::To(oi, oj) = down(seed, i, j) {
                if (oi - i).abs() > 1 || (oj - j).abs() > 1 {
                    v.push(((i, j), (oi, oj)));
                }
            }
        }
    }
    let v = Rc::new(v);
    MEMOS.with(|m| {
        let mut m = m.borrow_mut();
        if m.pits.len() >= MEMO_MAX / 64 {
            m.pits.clear();
        }
        m.pits.insert(key, v.clone());
    });
    v
}

/// Pits further than one step away that spill into node (i, j): their water joins the river there.
fn jumpers(seed: u64, i: i32, j: i32) -> Vec<(i32, i32)> {
    let (bi, bj) = (i.div_euclid(PIT_BLOCK), j.div_euclid(PIT_BLOCK));
    let r = (SPILL_REACH + PIT_BLOCK - 1) / PIT_BLOCK;
    let mut out = Vec::new();
    for b in bj - r..=bj + r {
        for a in bi - r..=bi + r {
            for &(p, o) in pit_block(seed, a, b).iter() {
                if o == (i, j) {
                    out.push(p);
                }
            }
        }
    }
    out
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
        if total < ACC_CAP {
            for (pi, pj) in jumpers(seed, i, j) {
                total = total.saturating_add(acc(seed, pi, pj)).min(ACC_CAP);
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
const MOUTH_GRADE: f32 = 0.6;
/// Drainage steps from the sea within which a river's level is capped (`sea_cap`).
const MOUTH_HOPS: u32 = 12;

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
        base = match down(seed, pi, pj) {
            Down::Pit => base,
            d => graded_level(seed, pi, pj, d, base),
        };
        MEMOS.with(|m| remember(&mut m.borrow_mut().level, (pi, pj, seed), base));
    }
    base
}

/// The level at node (i, j) given the level `below` at the node it drains into (`d`). The bed climbs from there at the
/// graded slope for the area the river drains, so rivers carve their own valleys: the land stands over the bed by as
/// much as the graded profile falls short of it. The valley never cuts deeper than the site lets it (`cap_at`): where
/// the land rises faster than the river can cut, the bed follows the land at that depth. It always stays
/// `MIN_INCISION` under the node's ground, never under the level below (water never runs uphill), and reaches the sea
/// at the sea's own level (`sea_cap`).
fn graded_level(seed: u64, i: i32, j: i32, d: Down, below: f32) -> f32 {
    let (x, z, h) = node(seed, i, j);
    let dist = match d {
        Down::To(ni, nj) => {
            let (nx, nz, _) = node(seed, ni, nj);
            ((nx - x).powi(2) + (nz - z).powi(2)).sqrt()
        }
        _ => NODE,
    };
    let a = acc(seed, i, j);
    let graded = (below + graded_slope(a) * dist).min(h - MIN_INCISION);
    let pinned = h - cap_at(seed, i, j, a);
    let mut l = graded.max(pinned).min(sea_cap(seed, i, j)).max(below);
    // A side valley hanging over a deeper main valley: its stream holds up to 14 blocks over the main river where they
    // meet and comes down in one fall (`Seg::hang`). Everything upstream grades up from the raised level.
    if let Some(lift) = hang_lift(seed, i, j, d, below, h) {
        l = l.max(below + lift);
    }
    // A pit whose river cuts out through the rim of its hollow: where the cut would be deeper than `BREACH_MAX`, the
    // hollow fills to a lake instead, its water that far under the pass, and the river leaves it through a notch.
    if slope_down(seed, i, j) == Down::Pit {
        if let Some((_, pass, _)) = spill(seed, i, j) {
            l = l.max(
                pass - if fills(seed, i, j, a) {
                    LAKE_FREEBOARD
                } else {
                    BREACH_MAX
                },
            );
        }
        // Near the coast the river still comes down to the sea's level.
        l = l.min(sea_cap(seed, i, j)).max(below);
    }
    l
}

/// Share of the eligible mountain junctions (`hang_lift`) where the side valley hangs: a few falls per range.
const HANG_CHANCE: f32 = 0.8;
/// Height range of a hanging valley's fall, in blocks.
const HANG_FALL: (f32, f32) = (4.0, 14.0);
/// A side stream hangs only where the river it joins drains at least this many times as many nodes.
const HANG_RATIO: u16 = 3;
/// A hanging valley needs at least this much valley depth above its node (`Site::cap`).
const HANG_CAP: f32 = 11.0;

/// How far node (i, j)'s stream stands over the river it joins, when its valley hangs over that river's valley: a
/// stream (not a great river) joining a river at least `HANG_RATIO` times its size, in the mountains or dry high
/// country, on a seeded share of such junctions. The lift is 4 to 14 blocks (a 16-block fall at most once the water rounds to its steps), never more than the ground allows (the
/// bed stays `MIN_INCISION` under it). `None` where the valley meets the river at its level.
fn hang_lift(seed: u64, i: i32, j: i32, d: Down, below: f32, h: f32) -> Option<f32> {
    let Down::To(ni, nj) = d else { return None };
    let a = acc(seed, i, j);
    if !(STREAM_ACC..GREAT_ACC).contains(&a) || acc(seed, ni, nj) < a.saturating_mul(HANG_RATIO) {
        return None;
    }
    let s = site(seed, i, j);
    if s.cap < HANG_CAP || s.mountains < 0.25 && s.wall < 1.2 {
        return None;
    }
    if rand(seed ^ salt::RIVER_HANG, i, j) >= HANG_CHANCE {
        return None;
    }
    let want = lerp(
        HANG_FALL.0,
        HANG_FALL.1,
        rand(seed ^ salt::RIVER_HANG_HEIGHT, i, j),
    );
    let lift = want.min(h - MIN_INCISION - below);
    (lift >= HANG_FALL.0).then_some(lift)
}

/// A filled hollow's lake radius: as wide as the hollow the water fills (the nodes under its pass), so the lake stays
/// inside its basin and never spills over ground lower than its water.
fn lake_radius(seed: u64, i: i32, j: i32) -> f32 {
    let n = spill(seed, i, j).map_or(1, |s| s.2) as f32;
    (n.sqrt() * NODE * 0.45).clamp(10.0, 64.0)
}

/// Share of the hollows draining at least `LAKE_ACC / 2` nodes that a river fills to a lake (the rest it cuts through).
const LAKE_CHANCE: f32 = 0.55;
/// A filled hollow's lake stands this far under its pass, where its river leaves through a shallow notch.
const LAKE_FREEBOARD: f32 = 0.5;

/// Whether pit (i, j) holds a lake that a river leaves (as `features` decides).
fn features_lake_pit(seed: u64, i: i32, j: i32) -> bool {
    slope_down(seed, i, j) == Down::Pit
        && matches!(down(seed, i, j), Down::To(..))
        && acc(seed, i, j) >= LAKE_ACC / 2
        && level(seed, i, j) - node(seed, i, j).2 > 2.0
}

/// Whether the river through pit (i, j) fills its hollow to a lake rather than cutting the rim down.
fn fills(seed: u64, i: i32, j: i32, acc: u16) -> bool {
    acc >= LAKE_ACC / 2 && rand(seed ^ salt::LAKE_FILL, i, j) < LAKE_CHANCE
}

/// The steepest a river's water may fall along its course, blocks per block. Steeper stretches are dry gullies (a
/// stream starts at their foot), so water never stands as a staircase down a mountainside.
const WET_SLOPE: f32 = 0.8;
/// Water falling more steeply than this along a segment comes down in steps (pools and falls, `Seg::steps`) instead of
/// a smooth slope.
const STEP_SLOPE: f32 = 0.12;
/// The tallest single fall in a stepped stretch, in blocks. `gen::add_falls` draws falls up to 8 tall.
pub const FALL_STEP: f32 = 6.0;

/// Whether the segment from node (i, j) holds water: it drains enough land (`STREAM_ACC`), falls no steeper than
/// `WET_SLOPE`, and the river below it is wet too (or it reaches the sea or a lake), so water never runs into a dry bed.
fn wet(seed: u64, i: i32, j: i32) -> bool {
    let key = (i, j, seed);
    if let Some(v) = MEMOS.with(|m| m.borrow().wet.get(&key).copied()) {
        return v;
    }
    // Walk down to a node whose answer is known (or the sea or a pit), then fill the path back up.
    let mut path = vec![];
    let mut cur = (i, j);
    let mut tail = loop {
        if let Some(v) = MEMOS.with(|m| m.borrow().wet.get(&(cur.0, cur.1, seed)).copied()) {
            break v;
        }
        match down(seed, cur.0, cur.1) {
            Down::To(ni, nj) => {
                path.push((cur, (ni, nj)));
                cur = (ni, nj);
            }
            _ => break true,
        }
    };
    for &((pi, pj), (ni, nj)) in path.iter().rev() {
        let (ax, az, _) = node(seed, pi, pj);
        let (bx, bz, _) = node(seed, ni, nj);
        let len = ((bx - ax).powi(2) + (bz - az).powi(2)).sqrt().max(1.0);
        let fall = level(seed, pi, pj) - level(seed, ni, nj);
        tail = tail && acc(seed, pi, pj) >= STREAM_ACC && fall / len <= WET_SLOPE;
        MEMOS.with(|m| remember(&mut m.borrow_mut().wet, (pi, pj, seed), tail));
    }
    tail
}

/// The deepest notch a river leaving a hollow cuts through its rim (`graded_level`).
const BREACH_MAX: f32 = 6.0;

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
            if a >= GULLY_ACC && best.is_none_or(|b| a > b.0) {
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
    /// One over the squared length of each piece between two points (`seg_distance`).
    inv_l2: [f32; PTS - 1],
    level: (f32, f32),
    half: (f32, f32),
    depth: (f32, f32),
    valley: (f32, f32),
    great: bool,
    /// Whether the segment holds water (a stream or a great river) or is a dry gully.
    wet: bool,
    /// Half-width of the flat valley floor (channel and flood plain) at each end.
    plain: (f32, f32),
    /// Rise of the valley walls, blocks per block past the floor.
    wall: f32,
    /// A steep stretch's water comes down in this many equal falls with flat pools between (0: a smooth slope).
    steps: u8,
    /// A hanging side valley: the water holds its level to `HANG_AT` along the way, then drops in one fall.
    hang: bool,
    /// Length of the segment, in blocks.
    len: f32,
    /// Bounding box of the points, grown by how far the river can shape the land.
    bbox: (f32, f32, f32, f32),
    /// Bounding box of the points alone (`sample` bounds the distance to the line from it).
    core: (f32, f32, f32, f32),
    /// How far from the line the channel and its valley reach (`landform::river`), at the wider end.
    near_reach: f32,
    /// The lowest valley floor anywhere on the line: the lower end's bed plus its bank.
    floor_min: f32,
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
        if a >= GULLY_ACC {
            f.seg = Some(segment(seed, i, j, ni, nj));
        }
        // A hollow the river spills out of holds a lake on the river where the river could not cut its rim down and
        // the water stands well over the hollow's floor (`graded_level`). Most hollows are cut through instead.
        let (x, z, h) = node(seed, i, j);
        let fill = level(seed, i, j) - h;
        if fill > 2.0 && a >= LAKE_ACC / 2 && slope_down(seed, i, j) == Down::Pit {
            f.lake = Some(PitLake {
                x,
                z,
                r: lake_radius(seed, i, j),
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
    /// For each tile (`TILE`), row by row, the segments whose box meets it.
    tiles: Vec<Vec<u16>>,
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
    let a = acc(seed, i, j);
    let wet = wet(seed, i, j);
    let half = if wet {
        (lerp(HALF.0, HALF.1, s0), lerp(HALF.0, HALF.1, s1))
    } else {
        (0.0, 0.0)
    };
    let valley = (lerp(VALLEY.0, VALLEY.1, s0), lerp(VALLEY.0, VALLEY.1, s1));
    let (sa, sb) = (site(seed, i, j), site(seed, ni, nj));
    // The flood plain: a big lowland river lies on a wide flat floor, a stream in the hills on a narrow one.
    let plain = (
        half.0 + 2.5 + 26.0 * s0 * sa.flat,
        half.1 + 2.5 + 26.0 * s1 * sb.flat,
    );
    let wall = sa.wall.min(sb.wall);
    let cap = cap_at(seed, i, j, a).max(cap_at(seed, ni, nj, acc(seed, ni, nj)));
    let reach =
        (half.1 * 5.0 + valley.1 * VALLEY_WIDEN).max(plain.0.max(plain.1) + cap / wall + 4.0);
    let mut bbox = (f32::MAX, f32::MAX, f32::MIN, f32::MIN);
    for &(x, z) in &pts {
        bbox = (bbox.0.min(x), bbox.1.min(z), bbox.2.max(x), bbox.3.max(z));
    }
    let drop = level(seed, i, j) - level(seed, ni, nj);
    // A river leaving a lake holds the lake's level for the first half of its way out, so its banks keep the lake in.
    let from_lake = features_lake_pit(seed, i, j);
    let hang = wet
        && hang_lift(
            seed,
            i,
            j,
            down(seed, i, j),
            level(seed, ni, nj),
            node(seed, i, j).2,
        )
        .is_some();
    let steps = if hang {
        0
    } else if wet && (drop > STEP_SLOPE * len || from_lake) {
        (drop / FALL_STEP).ceil().max(1.0) as u8
    } else {
        0
    };
    Seg {
        steps,
        hang,
        len,
        inv_l2: std::array::from_fn(|k| {
            let (dx, dz) = (pts[k + 1].0 - pts[k].0, pts[k + 1].1 - pts[k].1);
            1.0 / (dx * dx + dz * dz).max(1e-6)
        }),
        pts,
        level: (level(seed, i, j), level(seed, ni, nj)),
        half,
        depth: (lerp(DEPTH.0, DEPTH.1, s0), lerp(DEPTH.0, DEPTH.1, s1)),
        valley,
        great: acc(seed, ni, nj) >= GREAT_ACC,
        wet,
        plain,
        wall,
        core: bbox,
        near_reach: (half.0 * 5.0 + valley.0 * VALLEY_WIDEN)
            .max(half.1 * 5.0 + valley.1 * VALLEY_WIDEN),
        floor_min: level(seed, i, j).min(level(seed, ni, nj))
            + if wet {
                crate::landform::BANK
            } else {
                GULLY_FLOOR
            },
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
    let max_reach = (HALF.1 * 5.0 + VALLEY.1 * VALLEY_WIDEN)
        .max(HALF.1 + 27.0 + CAP_MAX / WALL_MIN + 4.0)
        + NODE * (1.0 + BEND);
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
    out.tiles = vec![Vec::new(); TILES * TILES];
    for (n, sg) in out.segs.iter().enumerate() {
        let b = sg.bbox;
        let t =
            |v: f32, o: f32| (((v - o) / TILE).floor() as i32).clamp(0, TILES as i32 - 1) as usize;
        for tj in t(b.1, z0)..=t(b.3, z0) {
            for ti in t(b.0, x0)..=t(b.2, x0) {
                out.tiles[ti + tj * TILES].push(n as u16);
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
    /// The water level a few blocks upstream (`LIP`): the banks stand over it, so beside a fall the bank holds the
    /// upper pool's water and not only the lower one's.
    pub lip: f32,
    /// The way the water runs at the nearest point of the middle line: a unit vector in x and z, downstream.
    pub dir: (f32, f32),
}

/// Blocks upstream the banks look for the water they must hold (`Near::lip`).
const LIP: f32 = 3.0;

/// The water level at `t` (0..=1) along a segment: a straight slope, or for a steep stretch flat pools with `steps`
/// equal falls between them, the falls evenly spaced. Exact at both ends, so neighbouring segments meet.
fn seg_level(s: &Seg, t: f32) -> f32 {
    if s.hang {
        return if t < HANG_AT { s.level.0 } else { s.level.1 };
    }
    if s.steps == 0 {
        return lerp(s.level.0, s.level.1, t);
    }
    let n = s.steps as f32;
    // Fall k sits at t = (k + 0.5) / n; past it the water stands one step lower.
    let k = (t * n + 0.5).floor().clamp(0.0, n);
    lerp(s.level.0, s.level.1, k / n)
}

/// Where along a hanging valley's last segment its fall stands: close to the main river, at the lip of its valley.
const HANG_AT: f32 = 0.8;

/// Distance from (x, z) to a segment's middle line, where along it (0..=1) the nearest point lies, and the unit
/// direction of the line there (segments run downstream, from a node to the node it drains into).
fn seg_distance(s: &Seg, x: f32, z: f32) -> (f32, f32, (f32, f32)) {
    let mut best = (f32::MAX, 0.0, 0usize);
    for k in 0..PTS - 1 {
        let (ax, az) = s.pts[k];
        let (bx, bz) = s.pts[k + 1];
        let (dx, dz) = (bx - ax, bz - az);
        let u = (((x - ax) * dx + (z - az) * dz) * s.inv_l2[k]).clamp(0.0, 1.0);
        let (px, pz) = (ax + dx * u, az + dz * u);
        let d2 = (x - px).powi(2) + (z - pz).powi(2);
        if d2 < best.0 {
            best = (d2, (k as f32 + u) / (PTS - 1) as f32, k);
        }
    }
    let k = best.2;
    let (dx, dz) = (s.pts[k + 1].0 - s.pts[k].0, s.pts[k + 1].1 - s.pts[k].1);
    let l = s.inv_l2[k].sqrt();
    (best.0.sqrt(), best.1, (dx * l, dz * l))
}

/// The nearest great river and the nearest stream to warped point (x, z), each `None` when none is near enough
/// to shape the land.
pub fn nearest(seed: u64, x: f32, z: f32) -> [Option<Near>; 2] {
    sample(seed, x, z, f32::NEG_INFINITY).0
}

/// The gentlest valley wall, blocks per block (`site`); it sets how far a valley can reach (`cell`).
const WALL_MIN: f32 = 0.6;
/// Side of a tile of a cell: `sample` looks only at the segments whose box meets the point's tile.
const TILE: f32 = 32.0;
/// Tiles along a cell's side.
const TILES: usize = (CELL_NODES as f32 * NODE / TILE) as usize;
/// Distance under which `sample` measures a segment in its first pass.
const SAMPLE_NEAR: f32 = 12.0;
/// How far a dry gully's floor lies over its level (a stream's floor is its bank, `landform::BANK` over the water).
const GULLY_FLOOR: f32 = 1.0;
/// Blocks over which the valley floor and the land round off into each other at the top of a valley wall.
pub const VALLEY_ROUND: f32 = 5.0;

/// The nearest great river and stream (as `nearest`), and the valley floor at warped point (x, z): the lowest of every
/// river's and gully's valley profile there (flat floor at its bank, then walls rising at the site's slope), or
/// `f32::MAX` where no valley reaches. The land is carved down to it (`landform::carve_valley`).
pub fn sample(seed: u64, x: f32, z: f32, cap: f32) -> ([Option<Near>; 2], f32) {
    let side = CELL_NODES as f32 * NODE;
    let (ci, cj) = ((x / side).floor() as i32, (z / side).floor() as i32);
    let c = cell(seed, ci, cj);
    let mut out: [Option<Near>; 2] = [None, None];
    let mut floor = cap;
    let t = |v: f32, o: f32| (((v - o) / TILE).floor() as i32).clamp(0, TILES as i32 - 1) as usize;
    let tile = &c.tiles[t(x, ci as f32 * side) + t(z, cj as f32 * side) * TILES];
    // The segments whose box holds the point, with a lower bound on their distance: the line lies inside `core`, so
    // the distance to that box is never more than the distance to the line. Looked at nearest first (two passes), so the floor and the best channel found early let most far ones be skipped unmeasured. Which segment
    // wins never depends on the order: a skipped one could not have won or lowered the floor.
    let mut cand: Vec<(f32, &Seg)> = Vec::with_capacity(tile.len());
    for &n in tile {
        let s = &c.segs[n as usize];
        let b = s.bbox;
        if x < b.0 || x > b.2 || z < b.1 || z > b.3 {
            continue;
        }
        let k = s.core;
        let bx = (k.0 - x).max(x - k.2).max(0.0);
        let bz = (k.1 - z).max(z - k.3).max(0.0);
        cand.push(((bx * bx + bz * bz).sqrt(), s));
    }
    for pass in 0..2 {
        for &(lower, s) in &cand {
            if (lower < SAMPLE_NEAR) != (pass == 0) {
                continue;
            }
            let slot = if s.great { 0 } else { 1 };
            let half_max = s.half.0.max(s.half.1);
            let near_ok = s.wet
                && lower <= s.near_reach
                && out[slot].is_none_or(|o| lower - half_max < o.d - o.half);
            let plain_max = s.plain.0.max(s.plain.1);
            let floor_ok = s.floor_min + s.wall * (lower - plain_max).max(0.0) < floor;
            if !near_ok && !floor_ok {
                continue;
            }
            let (d, t, dir) = seg_distance(s, x, z);
            let level = seg_level(s, t);
            let bank = level
                + if s.wet {
                    crate::landform::BANK
                } else {
                    GULLY_FLOOR
                };
            let f = bank + s.wall * (d - lerp(s.plain.0, s.plain.1, t)).max(0.0);
            floor = floor.min(f);
            if !s.wet {
                continue;
            }
            let half = lerp(s.half.0, s.half.1, t);
            let valley = lerp(s.valley.0, s.valley.1, t);
            if d > half * 5.0 + valley * VALLEY_WIDEN {
                continue;
            }
            let better = out[slot].is_none_or(|o| d - half < o.d - o.half);
            if better {
                out[slot] = Some(Near {
                    d,
                    half,
                    depth: lerp(s.depth.0, s.depth.1, t),
                    valley,
                    level,
                    lip: seg_level(s, (t - LIP / s.len).max(0.0)),
                    dir,
                });
            }
        }
    }
    // A channel never sits in another river's valley far under its own water: where two rivers run side by side at
    // different levels, the higher one keeps its banks and the lower valley stops at them (the higher water stood as a
    // wall over the lower floor).
    for n in out.iter().flatten() {
        if n.d < n.half + CHANNEL_KEEP {
            floor = floor.max(n.level + crate::landform::BANK);
        }
    }
    (out, if floor < cap { floor } else { f32::MAX })
}

/// Blocks past a channel's edge where the valley floor stays at the channel's banks (`sample`).
const CHANNEL_KEEP: f32 = 4.0;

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

/// Drainage facts about node (i, j) for tools (`hydromap stats`): its position and ground height, where it drains
/// (0 sea, 1 pit, 2 a neighbour), the node it drains to, how many nodes drain through it, its level, and where its
/// downhill path ends (0 sea, 1 a pit).
pub fn node_info(seed: u64, i: i32, j: i32) -> (f32, f32, f32, u8, (i32, i32), u16, f32, u8) {
    let (x, z, h) = node(seed, i, j);
    let (kind, to) = match down(seed, i, j) {
        Down::Sea => (0, (i, j)),
        Down::Pit => (1, (i, j)),
        Down::To(a, b) => (2, (a, b)),
    };
    let mut cur = (i, j);
    let mut end = 1;
    for _ in 0..4096 {
        match down(seed, cur.0, cur.1) {
            Down::Sea => {
                end = 0;
                break;
            }
            Down::Pit => break,
            Down::To(a, b) => cur = (a, b),
        }
    }
    (x, z, h, kind, to, acc(seed, i, j), level(seed, i, j), end)
}
