//! The Garden's water: lakes, rivers, the aqueduct, banks, footbridges, docks and shore trails (18 Dec 2026).
//!
//! A PURE overlay on `garden_layout`, like it deterministic and seedless, using only `+ - * /`, `floor`, `sqrt`.
//! Ask `overlay(x, y, z)`: `Some(cell)` replaces what the layout has at that cell (`Some(Cell::Air)` carves),
//! `None` leaves the layout alone. `cell(x, y, z)` is the two combined. Nothing here edits `garden_layout`.
//!
//! How it fits the terrain instead of sitting on it:
//!   * Every river is a Catmull-Rom spline resampled to one block, so it bends smoothly. Its water level follows the
//!     smoothed ground (one below), never climbs, and drops in whole blocks (a cascade where the ground falls fast).
//!   * Width wobbles along the course and the bed is a U (deepest in the middle, one block at the edge).
//!   * The ground is BLENDED into the water over `BANK` blocks: banks slope down to the shore (or are raised to it),
//!     so there is no cut-out hole. Shores are sand and gravel, then reeds, ferns and a few flowers.
//!   * Lakes are wobbly (a noise-bent ellipse), take their level from the water that feeds them, and carry a gravel
//!     shore trail and a plank dock. Rivers carry a trail too and are crossed by plank footbridges with rails.
//!   * The aqueduct is a spline too, with a constant slope. It rides on arches where the ground is low, becomes a
//!     stone-lined cutting where the ground is high, and spills into the east lake as a three-wide waterfall.
//!
//! Everything in here owns its footprint: any column in `footprint` may differ from the layout (props are cleared).
use crate::garden_layout::{self, Cell, GARDEN_SOIL, GARDEN_TURF};
use std::collections::{BTreeMap, BTreeSet};
use std::sync::OnceLock;

/// Blocks over which the ground blends into the water's edge.
pub const BANK: f64 = 7.0;
const TRAIL_FROM: f64 = 3.0;
const TRAIL_TO: f64 = 5.0;

/// What the ground callback answers: top y, the surface block, the block above it.
pub type GroundCol = (i32, Cell, Cell, i32);

fn hash(x: i32, z: i32, salt: u64) -> u64 {
    let mut h = (x as i64 as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15)
        ^ (z as i64 as u64).wrapping_mul(0xC2B2_AE3D_27D4_EB4F)
        ^ salt.wrapping_mul(0x1656_67B1_9E37_79F9);
    h ^= h >> 29;
    h = h.wrapping_mul(0xBF58_476D_1CE4_E5B9);
    h ^ (h >> 32)
}
fn rnd(x: i32, z: i32, salt: u64) -> f64 {
    (hash(x, z, salt) >> 11) as f64 / (1u64 << 53) as f64
}
fn smooth01(t: f64) -> f64 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}
/// Periodic 1-D value noise in [0, 1): `t` wraps every `period` units.
fn noise1(t: f64, period: i32, salt: u64) -> f64 {
    let i = t.floor();
    let f = smooth01(t - i);
    let a = (i as i32).rem_euclid(period);
    let b = (a + 1).rem_euclid(period);
    rnd(a, 0, salt) * (1.0 - f) + rnd(b, 0, salt) * f
}
fn dist(a: (f64, f64), b: (f64, f64)) -> f64 {
    let (dx, dz) = (a.0 - b.0, a.1 - b.1);
    (dx * dx + dz * dz).sqrt()
}

/// Catmull-Rom through `pts`, resampled at `step` blocks of arc length.
fn spline(pts: &[(f64, f64)], step: f64) -> Vec<(f64, f64)> {
    let n = pts.len();
    let mut dense = Vec::new();
    for i in 0..n - 1 {
        let (p0, p1, p2, p3) = (
            pts[i.saturating_sub(1)],
            pts[i],
            pts[i + 1],
            pts[(i + 2).min(n - 1)],
        );
        for k in 0..24 {
            let t = k as f64 / 24.0;
            let (t2, t3) = (t * t, t * t * t);
            let f = |a: f64, b: f64, c: f64, d: f64| {
                0.5 * (2.0 * b
                    + (-a + c) * t
                    + (2.0 * a - 5.0 * b + 4.0 * c - d) * t2
                    + (-a + 3.0 * b - 3.0 * c + d) * t3)
            };
            dense.push((f(p0.0, p1.0, p2.0, p3.0), f(p0.1, p1.1, p2.1, p3.1)));
        }
    }
    dense.push(pts[n - 1]);
    let mut out = vec![dense[0]];
    let (mut acc, mut prev) = (0.0, dense[0]);
    for &q in &dense[1..] {
        let mut seg = dist(prev, q);
        while acc + seg >= step && seg > 0.0 {
            let t = (step - acc) / seg;
            prev = (prev.0 + (q.0 - prev.0) * t, prev.1 + (q.1 - prev.1) * t);
            out.push(prev);
            seg = dist(prev, q);
            acc = 0.0;
        }
        acc += seg;
        prev = q;
    }
    out
}

fn tangent(s: &[(f64, f64)], i: usize) -> (f64, f64) {
    let (a, b) = (s[i.saturating_sub(1)], s[(i + 1).min(s.len() - 1)]);
    let l = dist(a, b).max(1e-9);
    ((b.0 - a.0) / l, (b.1 - a.1) / l)
}

#[derive(Clone, Copy, Debug)]
struct Water {
    surf: i32,
    bed: i32,
}
#[derive(Clone, Copy, Debug)]
struct Land {
    top: i32,
    surface: Cell,
    above: Cell,
}
/// One column the water module touches.
#[derive(Clone, Debug)]
struct Col {
    /// The layout's own top here, before reshaping.
    old: i32,
    /// The layout's lowest solid y here; below it is void, so reshaped ground must be filled down to meet it.
    bot: i32,
    /// Distance outside the water's edge (<= 0 inside it). Used to pick between overlapping sources.
    e: f64,
    water: Option<Water>,
    /// Where a higher neighbour pours in: the cells above the surface up to this y hold a settled fall.
    fall: Option<i32>,
    land: Option<Land>,
    /// Explicit cells, last wins: (y_lo, y_hi, cell). They beat water and land.
    stamps: Vec<(i32, i32, Cell)>,
    /// A channel carried on arches: nothing is filled under its floor.
    span: bool,
    /// Water in a tunnel: the last open cell over it. The mountain above that is left as it was. `None` is open sky.
    roof: Option<i32>,
}

/// A point `t` (0 to 1) along the ice-ridge channel: the straight line between the two lakes with a slow weave, so the
/// bore curves through the mountain like a carved river. The weave is nil at both lakes.
fn ridge_point(a: (f64, f64), b: (f64, f64), t: f64) -> (f64, f64) {
    let (dx, dz) = (b.0 - a.0, b.1 - a.1);
    let len = (dx * dx + dz * dz).sqrt().max(1e-9);
    let (nx, nz) = (-dz / len, dx / len);
    let env = (std::f64::consts::PI * t).sin();
    let w = 6.0 * (std::f64::consts::TAU * 1.5 * t + 0.8).sin()
        + 3.6 * (std::f64::consts::TAU * 3.5 * t + 2.1).sin()
        + 1.7 * (std::f64::consts::TAU * 8.0 * t + 0.4).sin();
    let o = w * env;
    (a.0 + dx * t + nx * o, a.1 + dz * t + nz * o)
}

/// What a column of the footprint is, for the map picture and for other threads that must avoid it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Water,
    Bank,
    Trail,
    Structure,
}

struct LakeSpec {
    name: &'static str,
    c: (f64, f64),
    rx: f64,
    rz: f64,
    /// cos and sin of the rotation, as literals so every machine agrees.
    rot: (f64, f64),
    depth: i32,
    trail: bool,
    /// Dock runs from the shore toward the centre along this direction (unit-ish), or none.
    dock: Option<(f64, f64)>,
    salt: u64,
}
struct RiverSpec<'a> {
    pts: &'a [(f64, f64)],
    hw: (f64, f64),
    depth: i32,
    trail: bool,
    /// Fractions along the course where a footbridge crosses.
    bridges: &'a [f64],
    salt: u64,
}

const LAKES: [LakeSpec; 5] = [
    LakeSpec {
        name: "spring pool",
        c: (-42.0, -168.0),
        rx: 6.5,
        rz: 5.0,
        rot: (0.9553, 0.2955),
        depth: 3,
        trail: false,
        dock: None,
        salt: 11,
    },
    LakeSpec {
        name: "hill reservoir",
        c: (96.0, -92.0),
        rx: 16.0,
        rz: 10.5,
        rot: (0.8253, -0.5646),
        depth: 4,
        trail: true,
        dock: Some((0.7, 0.7)),
        salt: 12,
    },
    LakeSpec {
        name: "mill lake",
        c: (-72.0, 12.0),
        rx: 31.0,
        rz: 20.0,
        rot: (0.9553, 0.2955),
        depth: 5,
        trail: true,
        dock: Some((0.97, -0.24)),
        salt: 13,
    },
    LakeSpec {
        name: "south lake",
        c: (-68.0, 150.0),
        rx: 23.0,
        rz: 14.0,
        rot: (0.9801, -0.1987),
        depth: 4,
        trail: true,
        dock: Some((-0.5, -0.87)),
        salt: 14,
    },
    LakeSpec {
        name: "orchard lake",
        c: (104.0, 58.0),
        rx: 25.0,
        rz: 16.5,
        rot: (0.9950, 0.0998),
        depth: 4,
        trail: true,
        dock: Some((-0.8, -0.6)),
        salt: 15,
    },
];
const SPRING: usize = 0;
const RESERVOIR: usize = 1;
const MILL: usize = 2;
const SOUTH: usize = 3;
const ORCHARD: usize = 4;

const RIVER_UP: RiverSpec = RiverSpec {
    pts: &[
        (-42.0, -166.0),
        (-44.0, -138.0),
        (-62.0, -110.0),
        (-50.0, -80.0),
        (-72.0, -52.0),
        (-60.0, -24.0),
        (-66.0, -6.0),
    ],
    hw: (2.2, 4.6),
    depth: 3,
    trail: true,
    bridges: &[0.58],
    salt: 21,
};
const RIVER_DOWN: RiverSpec = RiverSpec {
    pts: &[
        (-88.0, 30.0),
        (-112.0, 54.0),
        (-96.0, 84.0),
        (-80.0, 108.0),
        (-72.0, 136.0),
    ],
    hw: (3.0, 4.2),
    depth: 3,
    trail: true,
    bridges: &[0.30, 0.72],
    salt: 22,
};
/// Aqueduct control points. It leaves the reservoir and ends inside the orchard lake (truncated at its shore).
const AQUEDUCT: &[(f64, f64)] = &[
    (84.0, -84.0),
    (92.0, -60.0),
    (112.0, -34.0),
    (104.0, -6.0),
    (120.0, 20.0),
    (112.0, 46.0),
    (106.0, 58.0),
];
const AQ_PERIOD: i32 = 9;
/// Distance from the channel's centre line that the aqueduct's structure (walkway, parapet, ledge) reaches.
const AQ_OUTER: f64 = 3.9;
/// Where the aqueduct's water steps down: (sample, blocks). Uneven on purpose, so it climbs and drops in stages.
const AQ_DROPS: [(usize, i32); 6] = [(20, 3), (42, 4), (66, 4), (88, 5), (110, 4), (128, 5)];

/// All the water in the Garden, built once from a ground callback.
pub struct Network {
    cols: BTreeMap<(i32, i32), Col>,
    /// (name, centre x, centre z, surface y) of every lake.
    pub lakes: Vec<(&'static str, i32, i32, i32)>,
    /// Water level per sample along each river, upstream first (for the no-uphill test and the map).
    pub river_levels: Vec<Vec<i32>>,
    /// (fall ray x, z, stream end x, z, level) for each rim waterfall's feeder stream.
    pub stream_ends: Vec<(i32, i32, i32, i32, i32)>,
    /// Water level and length of the aqueduct, in blocks.
    pub aqueduct: (i32, i32, usize),
    /// (x, z, upper level, drop) of each aqueduct weir, where the stair flights are.
    pub weirs: Vec<(i32, i32, i32, i32)>,
    /// (x, z, level) of the aqueduct's last channel cell, where it spills into the orchard lake.
    pub spill: (i32, i32, i32),
    /// Water over open void: the tails of the falls that leave the island, and the floor pads they land in.
    void: BTreeMap<(i32, i32), Vec<(i32, i32, Cell)>>,
    /// (x, z, level) where water leaves the island edge and falls to the world floor.
    pub tails: Vec<(i32, i32, i32)>,
}

struct LakeShape {
    c: (f64, f64),
    rx: f64,
    rz: f64,
    rot: (f64, f64),
    salt: u64,
}
impl LakeShape {
    /// Signed distance outside the shore in blocks (<= 0 inside) and the 0..1 depth ratio (1 at the shore).
    fn probe(&self, x: i32, z: i32) -> (f64, f64) {
        let (dx, dz) = (x as f64 - self.c.0, z as f64 - self.c.1);
        let u = dx * self.rot.0 + dz * self.rot.1;
        let v = -dx * self.rot.1 + dz * self.rot.0;
        let r = ((u / self.rx) * (u / self.rx) + (v / self.rz) * (v / self.rz)).sqrt();
        // A "diamond angle" in [0, 4): no trig, wraps cleanly for the periodic noise.
        let p = u.abs() / (u.abs() + v.abs()).max(1e-9);
        let a = match (u >= 0.0, v >= 0.0) {
            (true, true) => p,
            (false, true) => 2.0 - p,
            (false, false) => 2.0 + p,
            (true, false) => 4.0 - p,
        };
        let wob = 1.0
            + 0.20 * (noise1(a * 3.0, 12, self.salt) * 2.0 - 1.0)
            + 0.10 * (noise1(a * 7.0, 28, self.salt + 50) * 2.0 - 1.0);
        ((r - wob) * self.rx.min(self.rz), r / wob)
    }
}

impl Network {
    pub fn build(ground: &dyn Fn(i32, i32) -> Option<GroundCol>) -> Network {
        let mut net = Network {
            cols: BTreeMap::new(),
            lakes: Vec::new(),
            river_levels: Vec::new(),
            stream_ends: Vec::new(),
            aqueduct: (0, 0, 0),
            weirs: Vec::new(),
            spill: (0, 0, 0),
            void: BTreeMap::new(),
            tails: Vec::new(),
        };
        let shapes: Vec<LakeShape> = LAKES
            .iter()
            .map(|l| LakeShape {
                c: l.c,
                rx: l.rx,
                rz: l.rz,
                rot: l.rot,
                salt: l.salt,
            })
            .collect();
        let ring_level = |i: usize| -> i32 {
            // The level a lake would like: a little under the average ground around its shore.
            let (l, s) = (&LAKES[i], &shapes[i]);
            let (mut sum, mut n, mut lo) = (0, 0, i32::MAX);
            for k in 0..16 {
                let a = k as f64 / 16.0 * 4.0;
                // walk out along that diamond-angle direction until outside
                let (ux, uz) = if a < 1.0 {
                    (1.0 - a, a)
                } else if a < 2.0 {
                    (-(a - 1.0), 2.0 - a)
                } else if a < 3.0 {
                    (-(3.0 - a), -(a - 2.0))
                } else {
                    (a - 3.0, -(4.0 - a))
                };
                let (wx, wz) = (ux * l.rot.0 - uz * l.rot.1, ux * l.rot.1 + uz * l.rot.0);
                let l2 = (wx * wx + wz * wz).sqrt().max(1e-9);
                let mut t = 2.0;
                loop {
                    let (x, z) = (
                        (s.c.0 + wx / l2 * t).floor() as i32,
                        (s.c.1 + wz / l2 * t).floor() as i32,
                    );
                    if s.probe(x, z).0 > 0.0 || t > 80.0 {
                        if let Some(g) = ground(x, z) {
                            sum += g.0;
                            n += 1;
                            lo = lo.min(g.0);
                        }
                        break;
                    }
                    t += 1.0;
                }
            }
            let avg = if n > 0 {
                sum / n
            } else {
                garden_layout::GROUND_Y + 2
            };
            (avg - 2).min(lo.max(avg - 3) - 0).max(avg - 4)
        };
        let mut surf = [0i32; 5];
        // Spring pool and hill reservoir are headwaters.
        surf[SPRING] = ring_level(SPRING);
        surf[RESERVOIR] = ring_level(RESERVOIR);
        // Aqueduct samples and level: constant slope down from the reservoir's level.
        let aq = spline(AQUEDUCT, 1.0);
        let aq_levels: Vec<i32> = (0..aq.len())
            .map(|i| {
                surf[RESERVOIR]
                    - AQ_DROPS
                        .iter()
                        .filter(|&&(at, _)| i >= at)
                        .map(|&(_, d)| d)
                        .sum::<i32>()
            })
            .collect();
        let aq_end = *aq_levels.last().unwrap();
        surf[ORCHARD] = ring_level(ORCHARD).min(aq_end - 2);
        // River from the spring pool down to the mill lake.
        let (up_samples, up_levels) = river_levels(&RIVER_UP, Some(surf[SPRING]), ground);
        surf[MILL] = no_single_step(ring_level(MILL), *up_levels.last().unwrap());
        let (down_samples, down_levels) = river_levels(&RIVER_DOWN, Some(surf[MILL]), ground);
        surf[SOUTH] = no_single_step(ring_level(SOUTH), *down_levels.last().unwrap());

        for (i, l) in LAKES.iter().enumerate() {
            net.lake(i, l, &shapes[i], surf[i], ground);
            net.lakes
                .push((l.name, l.c.0 as i32, l.c.1 as i32, surf[i]));
        }
        net.river(&RIVER_UP, &up_samples, &up_levels, ground);
        net.river(&RIVER_DOWN, &down_samples, &down_levels, ground);
        net.river_levels = vec![up_levels, down_levels];
        // One stream from the nearest lake to each of the underside's rim waterfalls, so the falls are fed.
        for (k, &[fx, fz]) in garden_layout::underside::FALL_DIRS.iter().enumerate() {
            let l = ((fx * fx + fz * fz) as f64).sqrt();
            let (dx, dz) = (fx as f64 / l, fz as f64 / l);
            // Rim point: march out along the ray until the island ends, then step back inside the fall channel.
            let mut t = 60.0;
            while garden_layout::column((dx * t) as i32, (dz * t) as i32).is_some() && t < 300.0 {
                t += 1.0;
            }
            // The stream runs on past the last ground column, so its water leaves the island over the edge.
            let end = (dx * (t + 2.0), dz * (t + 2.0));
            let li = (0..LAKES.len())
                .min_by(|&a, &b| {
                    dist(end, LAKES[a].c)
                        .partial_cmp(&dist(end, LAKES[b].c))
                        .unwrap()
                })
                .unwrap();
            let c = LAKES[li].c;
            let (vx, vz) = (end.0 - c.0, end.1 - c.1);
            let vl = (vx * vx + vz * vz).sqrt().max(1.0);
            let (ux, uz) = (vx / vl, vz / vl);
            let w = 7.0 * (rnd(k as i32, 3, 77) * 2.0 - 1.0);
            let start = (
                c.0 + ux * LAKES[li].rx.min(LAKES[li].rz) * 0.5,
                c.1 + uz * LAKES[li].rx.min(LAKES[li].rz) * 0.5,
            );
            let mid = |f: f64, s: f64| {
                (
                    start.0 + (end.0 - start.0) * f - uz * w * s,
                    start.1 + (end.1 - start.1) * f + ux * w * s,
                )
            };
            let pts = [start, mid(0.33, 1.0), mid(0.66, -0.7), end];
            let spec = RiverSpec {
                pts: &pts,
                hw: (1.6, 2.1),
                depth: 2,
                trail: false,
                bridges: &[],
                salt: 40 + k as u64,
            };
            let (sm, lv) = river_levels(&spec, Some(surf[li]), ground);
            net.river(&spec, &sm, &lv, ground);
            net.stream_ends
                .push((fx, fz, end.0 as i32, end.1 as i32, *lv.last().unwrap()));
        }
        net.quay(&shapes[RESERVOIR], surf[RESERVOIR], 71);
        net.aqueduct(
            &aq,
            &aq_levels,
            &shapes[RESERVOIR],
            &shapes[ORCHARD],
            surf[ORCHARD],
            ground,
        );
        net.ridge_channel(&shapes[SPRING], &shapes[RESERVOIR], surf[SPRING], ground);
        for (i, l) in LAKES.iter().enumerate() {
            if let Some(d) = l.dock {
                net.dock(&shapes[i], d, surf[i], ground);
            }
        }
        net.settle(ground);
        // Rocks along the reservoir's shore (the spill falls straight into the lake, bare).
        net.boulders(None, Some((&shapes[RESERVOIR], -2.5)), 32);
        net.seal(ground);
        net
    }

    fn col_mut(
        &mut self,
        x: i32,
        z: i32,
        ground: &dyn Fn(i32, i32) -> Option<GroundCol>,
    ) -> Option<&mut Col> {
        if !self.cols.contains_key(&(x, z)) {
            let g = ground(x, z)?;
            self.cols.insert(
                (x, z),
                Col {
                    old: g.0,
                    bot: g.3,
                    e: f64::MAX,
                    water: None,
                    fall: None,
                    land: None,
                    stamps: Vec::new(),
                    span: false,
                    roof: None,
                },
            );
        }
        self.cols.get_mut(&(x, z))
    }

    /// The ice-ridge channel: the spring pool's water runs through the mountain to the reservoir at the spring's own
    /// level. Through high rock it is a buried tunnel (flat walkways either side, chain and lantern on the walls); over
    /// low ground a cutting; over the valley a bridge on piers. A window branch leaves the south wall and falls out
    /// onto the mountain face into a small pool. The reservoir end drops into the lake as a settled fall.
    fn ridge_channel(
        &mut self,
        from: &LakeShape,
        to: &LakeShape,
        level: i32,
        ground: &dyn Fn(i32, i32) -> Option<GroundCol>,
    ) {
        let (a, b) = (from.c, to.c);
        let len = dist(a, b);
        let steps = (len * 2.0) as usize;
        let s: Vec<(f64, f64)> = (0..=steps)
            .map(|k| ridge_point(a, b, k as f64 / steps as f64))
            .collect();
        let mut i0 = 0;
        while i0 + 2 < s.len()
            && from.probe(s[i0].0.floor() as i32, s[i0].1.floor() as i32).0 <= 0.0
        {
            i0 += 1;
        }
        let mut n = s.len();
        for (i, p) in s.iter().enumerate().skip(i0) {
            if to.probe(p.0.floor() as i32, p.1.floor() as i32).0 <= 0.0 {
                n = i;
                break;
            }
        }
        // The river swells and pinches as it goes: half its width at each sample.
        let half = |i: usize| 1.0 + 1.1 * noise1(i as f64 / 11.0, 64, 86);
        // Columns near the river, by their distance from its edge (negative in the water).
        let mut best: BTreeMap<(i32, i32), (f64, usize)> = BTreeMap::new();
        for (i, &p) in s[..n].iter().enumerate().skip(i0) {
            let (cx, cz) = (p.0.floor() as i32, p.1.floor() as i32);
            for z in cz - 7..=cz + 7 {
                for x in cx - 7..=cx + 7 {
                    // Past the middle of the way the banks are ragged: bays bitten out of them, never narrowed.
                    let bay = if i * 2 > n {
                        1.3 * rnd(x.div_euclid(2), z.div_euclid(2), 72)
                    } else {
                        0.0
                    };
                    let d = dist((x as f64, z as f64), p) - half(i) - bay;
                    if d <= 4.4 {
                        let e = best.entry((x, z)).or_insert((f64::MAX, 0));
                        if d < e.0 {
                            *e = (d, i);
                        }
                    }
                }
            }
        }
        // Two natural drops of two blocks. (A drop of one would let its water creep over the pool below.)
        let level_at = |i: usize| {
            let t = i as f64 / n as f64;
            level
                - match t {
                    t if t < 0.27 => 0,
                    t if t < 0.62 => 2,
                    _ => 4,
                }
        };
        // How far the bank stands over the lower water beside a drop, in half blocks: level with the upper bank at the
        // drop itself, then down half a block at a time, so it is walked without a jump.
        let bank_rise = |i: usize| {
            (1..=11usize)
                .find(|&k| level_at(i.saturating_sub(k)) > level_at(i))
                .map_or(0, |k| {
                    let h = level_at(i - k) - level_at(i);
                    (2 * h - (k as i32 - 2).max(0) / 2).max(0)
                })
        };
        let plain = Cell::Block("stone_brick");
        // Where the channel runs underground: every stretch whose middle has rock over the water. Short dips between
        // two such stretches are roofed over too, so a tunnel is open to the sky nowhere between its two mouths.
        let mut covered: Vec<bool> = (0..n)
            .map(|i| {
                ground(s[i].0.floor() as i32, s[i].1.floor() as i32)
                    .is_some_and(|g| g.0 > level_at(i))
            })
            .collect();
        for (want, longest) in [(true, 16), (false, 12)] {
            let mut i = i0;
            while i < n {
                let end = (i..n).find(|&j| covered[j] != covered[i]).unwrap_or(n);
                let inner = !want || (i > i0 && end < n);
                if covered[i] != want && end - i < longest && inner {
                    covered[i..end].fill(want);
                }
                i = end;
            }
        }
        // The rock over a tunnel: the mountain's own top, or a low hump of rock where the ground is too thin to hide it.
        let ceiling = |i: usize| {
            (i.saturating_sub(9)..=(i + 1).min(n - 1))
                .map(level_at)
                .max()
                .unwrap()
                + 3
        };
        let hump =
            |x: i32, z: i32, i: usize| ceiling(i) + 2 + i32::from(rnd(x / 2, z / 2, 89) < 0.5);
        let rock = |x: i32, y: i32, z: i32| {
            Cell::Block(match rnd(x + 31 * y, z - 17 * y, 88) {
                v if v < 0.25 => "andesite",
                v if v < 0.33 => "mossy_cobble",
                _ => "stone",
            })
        };
        // The floor of the tunnel: the mountain's own stone and the gravel the river leaves.
        let floor = |x: i32, z: i32| {
            Cell::Block(
                match rnd(x, z, 85) + 0.35 * rnd(x.div_euclid(3), z.div_euclid(3), 84) {
                    v if v < 0.40 => "stone",
                    v if v < 0.62 => "gravel",
                    v if v < 0.88 => "andesite",
                    v if v < 1.00 => "mossy_cobble",
                    _ => "gravel",
                },
            )
        };
        // What lies on the rock heaped over and beside the river: snow on the shoulders, scree lower down.
        let skin = |x: i32, z: i32, over: i32| {
            let r = 0.6 * rnd(x.div_euclid(4), z.div_euclid(4), 75) + 0.4 * rnd(x, z, 75);
            Cell::Block(match r {
                r if over >= 6 && r < 0.05 * f64::from(over) => "snow",
                r if r < 0.40 => "stone",
                r if r < 0.55 => "gravel",
                r if r < 0.75 => "andesite",
                _ => "cobble",
            })
        };
        // The slope that climbs away from the open river near a mouth, `d` blocks from the water.
        let scree = |x: i32, z: i32, l: i32, d: f64| {
            l + 1
                + ((d - 2.6).max(0.0) * 1.3 + 2.6 * rnd(x.div_euclid(2), z.div_euclid(2), 71))
                    as i32
        };
        // At a lake's edge heaped rock starts low and climbs away from the water, so no column of it stands in the shallows.
        let ashore = |x: i32, z: i32, l: i32| {
            let e = from.probe(x, z).0.min(to.probe(x, z).0).max(0.0);
            l + 1 + (e * 1.7 + 1.5 * rnd(x, z, 73)) as i32
        };
        // The samples where a tunnel meets the open: rough rock arches rather than cut squares.
        let mouths: Vec<usize> = (i0..n)
            .filter(|&i| {
                covered[i] && (i == i0 || i + 1 == n || !covered[i - 1] || !covered[i + 1])
            })
            .collect();
        for (&(x, z), &(d, i)) in &best {
            let Some(g) = ground(x, z) else { continue };
            let l = level_at(i);
            let lo = [i.saturating_sub(1), i, i + 1]
                .iter()
                .map(|&j| level_at(j))
                .min()
                .unwrap()
                - 4;
            let rise = bank_rise(i);
            let Some(c) = self.col_mut(x, z, ground) else {
                continue;
            };
            if c.water.is_some() {
                continue;
            }
            // Round a lake the ground is its graded bank, not the mountain that stood there: the tunnel comes out of
            // that slope, where the old height would leave a pillar on each side of the mouth.
            let top = c.land.map_or(g.0, |b| b.top.min(g.0));
            c.land = None;
            let tunnel = covered[i];
            let near = mouths.iter().map(|&m| m.abs_diff(i)).min().unwrap_or(99);
            // On the ground the walls stand back unevenly; over the valley the bridge keeps a straight edge. It ends
            // short of the mouths, where a bank of loose rock carries the river to the tunnel.
            let bridge = !tunnel && top < l - 1 && near > 14;
            let edge = if bridge {
                2.2
            } else {
                2.2 + 1.2 * rnd(x.div_euclid(2), z.div_euclid(2), 83)
            };
            let walk = d <= edge;
            if walk {
                // The lakes' shore paths came first and stop at the river.
                c.stamps.clear();
            }
            let moss = rnd(x, z, 97) < 0.3;
            let brick = Cell::Block(if moss {
                "mossy_stone_brick"
            } else {
                "stone_brick"
            });
            // The roof is a rough vault: highest over the water, lower at the walls, and higher again at the mouths.
            let ceil = if tunnel {
                let vault = match d {
                    d if d <= 0.4 => i32::from(near <= 9) + i32::from(near <= 5),
                    d if d <= 1.4 => i32::from(near <= 6),
                    _ => 0,
                };
                let high = ceiling(i);
                let sag = i32::from(d > 1.8 && rise == 0 && (rnd(x, z, 82) < 0.6 || near <= 5));
                let lift = i32::from(vault == 0 && d < 1.0 && rnd(x / 2, z / 2, 81) < 0.4);
                high - sag + if high == l + 3 { vault + lift } else { 0 }
            } else {
                (l + 3).max(g.0 + 1)
            };
            if tunnel {
                let mut over = hump(x, z, i).max(ceil + 2) - ((d - 3.0).max(0.0) * 1.5) as i32;
                if !walk {
                    over = over.min(ashore(x, z, l));
                }
                if top >= over && top < g.0 {
                    c.stamps.push((top, top, skin(x, z, top - l)));
                    c.stamps.push((top + 1, g.0 + 1, Cell::Air));
                }
                if top < over {
                    // Too little rock here: heap more on, capped with the ground's own surface.
                    let from = if walk { ceil + 1 } else { top.min(lo) };
                    c.stamps.extend((from..over).map(|y| (y, y, rock(x, y, z))));
                    c.stamps.push((over, over, skin(x, z, over - l)));
                    c.stamps.push((over + 1, over.max(g.0) + 1, Cell::Air));
                }
            }
            if d <= 0.0 {
                let bed = if bridge { plain } else { floor(x, z) };
                c.stamps.push((lo, l - 2, bed));
                c.water = Some(Water {
                    surf: l,
                    bed: l - 2,
                });
                c.e = -1.0;
                c.span = true;
                c.roof = tunnel.then_some(ceil);
                c.stamps.push((l - 1, l, Cell::Block("water")));
                if !bridge && top < lo {
                    c.stamps
                        .extend((top - 1..lo).map(|y| (y, y, rock(x, y, z))));
                }
            } else if walk {
                let ground = if bridge { brick } else { floor(x, z) };
                let step = l + rise / 2;
                c.stamps.push((lo, step, ground));
                c.span = true;
                c.stamps.push((step + 1, ceil, Cell::Air));
                if rise % 2 == 1 {
                    let slab = if moss {
                        "mossy_cobble_slab"
                    } else {
                        "stone_brick_slab"
                    };
                    c.stamps.push((step + 1, step + 1, Cell::Block(slab)));
                }
                if d > 1.6 && i % 12 == 0 && rise == 0 && (bridge || (tunnel && near > 10)) {
                    // Chain and lantern hang from the roof in the tunnel, a post and lantern in the open.
                    if tunnel {
                        c.stamps.push((ceil, ceil, Cell::Block("lantern_hanging")));
                    } else {
                        c.stamps
                            .push((l + 1, l + 2, Cell::Block("stone_brick_wall")));
                        c.stamps.push((l + 3, l + 3, Cell::Block("lantern")));
                    }
                }
                if bridge && top < l - 3 && i % 8 == 0 && d > 0.4 {
                    // Bridge pier down to the valley floor.
                    c.stamps.push((top - 1, l - 5, plain));
                }
                if !bridge && top < lo {
                    c.stamps
                        .extend((top - 1..lo).map(|y| (y, y, rock(x, y, z))));
                }
            } else if tunnel {
                // Bare rock walls, in the mountain's own stone.
                let up = (ceil + 1).min(top.max(ceil + 1 - ((d - 3.0).max(0.0) * 1.5) as i32));
                let up = up.min(top.max(ashore(x, z, l)));
                c.stamps.extend((lo..=up).map(|y| (y, y, rock(x, y, z))));
            } else if bridge && d <= 3.2 {
                // Bridge parapet.
                c.stamps.push((lo, l + 1, brick));
                if d <= 2.8 && i % 7 == 0 {
                    c.stamps
                        .push((l + 2, l + 2, Cell::Block("stone_brick_wall")));
                }
            } else if !bridge && !tunnel && top > scree(x, z, l, d) {
                // Outside the mouths the cut's walls are broken down to a slope.
                let h = scree(x, z, l, d);
                c.stamps.extend((lo..h).map(|y| (y, y, rock(x, y, z))));
                c.stamps.push((h, h, skin(x, z, h - l)));
                c.stamps.push((h + 1, g.0 + 2, Cell::Air));
            } else if !bridge && top <= l {
                // A low broken bank where the ground falls away.
                let bank = l + i32::from(rnd(x, z, 80) < 0.5);
                c.stamps
                    .extend((lo.min(top)..=bank).map(|y| (y, y, rock(x, y, z))));
                c.stamps.push((bank, bank, skin(x, z, 0)));
            }
        }
        // The flanks: one even slope of loose rock from the tunnel's walls, and from the banks outside its mouths, down to
        // the ground, a little under a block for each block out. A lake's bank is raised to meet it.
        let mut flanks: BTreeMap<(i32, i32), i32> = BTreeMap::new();
        let mut cuts: BTreeMap<(i32, i32), i32> = BTreeMap::new();
        for (i, &p) in s[..n].iter().enumerate().skip(i0) {
            let near = mouths.iter().map(|&m| m.abs_diff(i)).min().unwrap_or(99);
            let crest = match covered[i] {
                true => ceiling(i) + 2,
                false if near <= 14 => level_at(i),
                false => continue,
            };
            let (cx, cz) = (p.0.floor() as i32, p.1.floor() as i32);
            for z in cz - 22..=cz + 22 {
                for x in cx - 22..=cx + 22 {
                    let d = dist((x as f64, z as f64), p);
                    if d <= 22.0 && !best.contains_key(&(x, z)) {
                        if !covered[i] && d <= 12.0 {
                            let c = scree(x, z, level_at(i), d - half(i));
                            let e = cuts.entry((x, z)).or_insert(c);
                            *e = (*e).min(c);
                        }
                        // The small hill by the reservoir is a spur of the mountain to its north: on that side its back
                        // runs nearly level until it meets the slope.
                        let spur = covered[i] && i * 2 > n && (z as f64) < p.1;
                        let fall = if spur { 0.3 } else { 0.85 };
                        let h = crest
                            - ((d - 5.4).max(0.0) * fall
                                + 1.3 * rnd(x.div_euclid(3), z.div_euclid(3), 87))
                                as i32;
                        let e = flanks.entry((x, z)).or_insert(h);
                        *e = (*e).max(h);
                    }
                }
            }
        }
        for (&(x, z), &cut) in &cuts {
            let cut = cut.max(flanks.get(&(x, z)).copied().unwrap_or(cut));
            let Some(g) = ground(x, z).filter(|g| g.0 > cut) else {
                continue;
            };
            let Some(c) = self.col_mut(x, z, ground) else {
                continue;
            };
            if c.water.is_none() && c.land.is_none() && c.stamps.is_empty() {
                c.stamps.push((cut - 2, cut - 1, rock(x, cut, z)));
                c.stamps.push((cut, cut, skin(x, z, cut - level)));
                c.stamps.push((cut + 1, g.0 + 2, Cell::Air));
            }
        }
        // Straight on from the first mouth lies the spring pool; its far bank keeps its own shape.
        let (ox, oz) = (s[i0].0 - a.0, s[i0].1 - a.1);
        let far = |x: i32, z: i32| {
            (x as f64 - a.0) * ox + (z as f64 - a.1) * oz < 0.6 * (ox * ox + oz * oz)
        };
        for ((x, z), h) in flanks {
            if far(x, z) {
                continue;
            }
            let h = h.min(ashore(x, z, h.max(level - 4).min(level)));
            let Some(g) = ground(x, z) else {
                continue;
            };
            let Some(c) = self.col_mut(x, z, ground) else {
                continue;
            };
            let top = c.land.map_or(g.0, |b| b.top);
            if c.water.is_none() && c.stamps.is_empty() && top < h {
                c.land = None;
                c.stamps.extend((top - 3..h).map(|y| (y, y, rock(x, y, z))));
                c.stamps.push((h, h, skin(x, z, h - level)));
                c.stamps.push((h + 1, h.max(g.0) + 1, Cell::Air));
            }
        }
        // The faces the mouths open in are bare rock, not the soil that a sheer cut would show.
        for &m in &mouths {
            let (p, l) = (s[m], level_at(m));
            for z in p.1 as i32 - 9..=p.1 as i32 + 9 {
                for x in p.0 as i32 - 9..=p.0 as i32 + 9 {
                    let Some(g) = ground(x, z).filter(|_| dist((x as f64, z as f64), p) <= 8.0)
                    else {
                        continue;
                    };
                    let inside = best
                        .get(&(x, z))
                        .filter(|_| self.cols.get(&(x, z)).is_some_and(|c| c.span));
                    let from = inside.map_or(l + 1, |b| ceiling(b.1) + 1);
                    let Some(c) = self.cols.get_mut(&(x, z)) else {
                        continue;
                    };
                    if c.land.is_some() || (c.water.is_some() && c.roof.is_none()) {
                        continue;
                    }
                    if inside.is_some_and(|b| !covered[b.1]) {
                        continue;
                    }
                    c.stamps
                        .splice(0..0, (from..g.0).map(|y| (y, y, rock(x, y, z))));
                }
            }
        }
        let lv: Vec<i32> = (0..n).map(level_at).collect();
        self.window_fall(&s[..n], i0, &lv, ground);
    }

    /// The window: a three-wide branch leaves the channel through the mountain's south wall and drops onto the face
    /// into a small pool. Picked as the shortest cut from a buried stretch to a face lower than the channel.
    fn window_fall(
        &mut self,
        s: &[(f64, f64)],
        i0: usize,
        lv: &[i32],
        ground: &dyn Fn(i32, i32) -> Option<GroundCol>,
    ) {
        let mut pick: Option<(usize, usize, i32, i32)> = None; // (run, sample, dx, dz) dx,dz unit step as (i32 sign)
        for i in (i0 + 30..s.len().saturating_sub(30)).step_by(2) {
            let l = lv[i];
            let t = tangent(s, i);
            // South side: the normal with the larger +z.
            let nrm = if t.0 >= 0.0 { (-t.1, t.0) } else { (t.1, -t.0) };
            for r in 3..=44usize {
                let x = (s[i].0 + nrm.0 * r as f64).round() as i32;
                let z = (s[i].1 + nrm.1 * r as f64).round() as i32;
                let Some(g) = ground(x, z) else { break };
                if g.0 < l - 3 {
                    // Only the gully that faces the path below: the pool, its ledge and the view are made for it.
                    let gully = (-2..=6).contains(&x);
                    if gully && (6..=44).contains(&r) && pick.map_or(true, |p| r < p.0) {
                        pick = Some((r, i, (nrm.0 * 1000.0) as i32, (nrm.1 * 1000.0) as i32));
                    }
                    break;
                }
            }
        }
        let Some((run, i, nx, nz)) = pick else { return };
        let l = lv[i];
        let nrm = (nx as f64 / 1000.0, nz as f64 / 1000.0);
        let plain = Cell::Block("stone_brick");
        // The branch: a three-wide arm of the river leaves the channel and runs under the mountain to a cave mouth, which
        // opens into a cleft in the cliff near the face.
        let point = |r: f64, t: f64| {
            (
                s[i].0 + nrm.0 * r - nrm.1 * t,
                s[i].1 + nrm.1 * r + nrm.0 * t,
            )
        };
        let head = run as f64 - 8.0;
        let surf = l - 28; // the pool at the foot of the fall
        let mut bore: BTreeSet<(i32, i32)> = BTreeSet::new();
        let (mx, mz) = point(head / 2.0, 0.0);
        let span = head as i32 / 2 + 6;
        for z in mz as i32 - span..=mz as i32 + span {
            for x in mx as i32 - span..=mx as i32 + span {
                let (vx, vz) = (x as f64 - s[i].0, z as f64 - s[i].1);
                let (r, t) = (vx * nrm.0 + vz * nrm.1, (vz * nrm.0 - vx * nrm.1).abs());
                // The arm widens and its roof lifts as it nears the mouth.
                let near = r > head - 6.0;
                let half = if near { 2.5 } else { 1.5 };
                if !(1.0..head).contains(&r) || t > half + 1.5 || (r < 5.5 && t > half) {
                    continue;
                }
                let Some(g) = ground(x, z) else { continue };
                let Some(c) = self.col_mut(x, z, ground) else {
                    continue;
                };
                if c.water.is_some() {
                    continue; // the channel itself
                }
                if t > half {
                    // Rock walls either side, so the arm does not leak out sideways.
                    c.stamps
                        .push(((g.0 - 6).min(l - 4), l + 3, Cell::Block("stone")));
                    continue;
                }
                bore.insert((x, z));
                c.land = None;
                c.stamps.clear();
                c.roof = Some(l + 3 + i32::from(near && t <= 1.5));
                c.stamps.push((l - 4, l - 2, plain));
                c.stamps.push((l - 1, l, Cell::Block("water")));
                if g.0 < l + 7 {
                    // A brow of rock over the cave mouth where the cliff is thin.
                    c.stamps.push((l + 5, l + 7, Cell::Block("stone")));
                }
                if (3.0..5.0).contains(&r) {
                    // The walkway crosses the arm on a low slab bridge.
                    c.stamps
                        .push((l + 1, l + 1, Cell::Block("stone_brick_slab")));
                }
                c.water = Some(Water {
                    surf: l,
                    bed: l - 2,
                });
                c.e = -1.0;
                c.span = true;
            }
        }
        // The cascade: a stream runs out along the floor of the cleft and drops over three ledges into the pool as one
        // sheet, wider at every ledge. `settle` makes the falls between them.
        let mut cascade: BTreeMap<(i32, i32), i32> = BTreeMap::new();
        let end = point(run as f64, 0.0);
        let (ex, ez) = (end.0.round() as i32, end.1.round() as i32);
        for z in ez - 16..=ez + 16 {
            for x in ex - 16..=ex + 16 {
                let (vx, vz) = (x as f64 - s[i].0, z as f64 - s[i].1);
                let r = vx * nrm.0 + vz * nrm.1 - run as f64;
                let t = vz * nrm.0 - vx * nrm.1;
                // One joined sheet: each ledge runs unbroken under the one above and spreads past it, more to one side
                // than the other. The lips bow gently, because lanes that jut out one by one read as pillars.
                let bow = r + 0.7 * (t * 0.8 + 0.6).sin();
                let ledge = |back: f64, front: f64, left: f64, right: f64| {
                    let (mid, half) = ((left + right) / 2.0, (right - left) / 2.0);
                    // The ends draw back toward the cliff, so a ledge is a curve and not a box. It starts (`back`) near the lip
                    // above it: wrapped round behind, it would stand beside a fall two ledges up and leak.
                    let end = ((t - mid) / half).abs();
                    end <= 1.0 && r >= back && bow <= front - 1.6 * end.powi(3)
                };
                let level = if (-8.6..=-5.2).contains(&r) && t.abs() <= 2.5 {
                    l
                } else if ledge(-6.4, -2.8, -2.6, 3.6) {
                    l - 7
                } else if ledge(-4.4, -0.6, -5.2, 3.8) {
                    l - 16
                } else if ledge(-2.2, 1.8, -5.8, 5.4) {
                    l - 22
                } else {
                    continue;
                };
                if bore.contains(&(x, z)) {
                    continue;
                }
                let Some(g) = ground(x, z) else { continue };
                let Some(c) = self.col_mut(x, z, ground) else {
                    continue;
                };
                c.land = None;
                c.stamps.clear();
                c.stamps
                    .push((g.0.min(surf) - 8, level - 1, Cell::Block("stone")));
                c.water = Some(Water {
                    surf: level,
                    bed: level - 1,
                });
                c.e = -1.0;
                c.span = false;
                cascade.insert((x, z), level);
            }
        }
        // The plunge pool: a round tarn on a rock ledge that fills the gully between two ribs of the cliff. The fall lands
        // near its back wall, boulders stand round the rim, and the ledge runs down the gully as a broken rock slope, so
        // the mountain carries the pool instead of a pillar.
        const RAD: f64 = 6.8;
        const RIM: f64 = RAD + 2.2;
        const REACH: i32 = 26;
        let (px, pz) = (
            (s[i].0 + nrm.0 * (run + 5) as f64).round() as i32,
            (s[i].1 + nrm.1 * (run + 5) as f64).round() as i32,
        );
        for dz in -REACH..=REACH {
            for dx in -REACH..=REACH {
                let (x, z) = (px + dx, pz + dz);
                // The outline swells and dips a little, so no side of the pool is a straight run.
                let turn = (dz as f64).atan2(dx as f64);
                let wave = 0.6 * (turn * 3.0 + 1.0).sin() + 0.4 * (turn * 5.0 + 2.0).sin();
                let r = ((dx * dx + dz * dz) as f64).sqrt() - wave;
                // How far this column lies out from the cliff, along the way the fall faces.
                let out = dx as f64 * nrm.0 + dz as f64 * nrm.1;
                let Some(g) = ground(x, z) else { continue };
                // The slope under the ledge: about two blocks down for each block out, in uneven steps.
                let slope = surf
                    - 1
                    - ((r - RIM) * 1.9 + 2.5 * rnd(x.div_euclid(2), z.div_euclid(2), 97)) as i32;
                // The rock on the open side is laid back from the rim, so the pool shows from the side.
                let laid_back = surf + 2 + ((r - RIM).max(0.0) * 2.0) as i32;
                let cut = out > -1.0 && r <= RIM + 10.0 && g.0 > laid_back;
                if r > RIM && !cut && (out < -2.0 || slope <= g.0) {
                    continue;
                }
                let Some(c) = self.col_mut(x, z, ground) else {
                    continue;
                };
                if c.water.is_some() {
                    continue;
                }
                let rock = Cell::Block(match rnd(x, z, 98) {
                    v if v < 0.3 => "andesite",
                    v if v < 0.42 => "mossy_cobble",
                    _ => "stone",
                });
                let from = g.0.min(surf) - 6;
                if r <= RAD {
                    // Shallow at the edge and three deep in the middle.
                    let bed = if r > RAD - 1.3 { surf - 1 } else { surf - 3 };
                    c.land = None;
                    c.stamps.push((from, bed, rock));
                    // The column over the water is open to the sky (`overlay` clears it, falls aside).
                    c.water = Some(Water { surf, bed });
                    c.e = -1.0;
                    c.span = false;
                } else if r <= RIM {
                    // The rim: a low lip with five clumps of boulders standing two to four blocks over the water.
                    let clump = (turn * 5.0 + 0.6).sin();
                    let top = match clump {
                        v if v > 0.75 => surf + 3 + i32::from(rnd(x, z, 99) < 0.4),
                        v if v > 0.35 => surf + 2,
                        _ => surf + 1,
                    };
                    c.stamps.push((from, top, rock));
                    if g.0 > surf && rnd(x, z, 96) < 0.45 {
                        // Spray keeps the cliff behind the pool mossy too.
                        c.stamps
                            .push((surf, top.min(g.0), Cell::Block("mossy_cobble")));
                    }
                    if out > -1.0 && g.0 > top {
                        c.stamps.push((top + 1, g.0 + 1, Cell::Air));
                    }
                } else if cut {
                    c.stamps.push((laid_back + 1, g.0 + 1, Cell::Air));
                } else {
                    c.stamps.push((from, slope, rock));
                }
            }
        }
        // The cleft: its sides climb away from the water, and the rock beside each ledge stands a block or two over it.
        for z in ez - 18..=ez + 18 {
            for x in ex - 18..=ex + 18 {
                if cascade.contains_key(&(x, z)) {
                    continue;
                }
                let Some(g) = ground(x, z) else { continue };
                let mut side = i32::MAX;
                let mut hold = i32::MIN;
                for (&(wx, wz), &level) in &cascade {
                    let (dx, dz) = ((x - wx) as f64, (z - wz) as f64);
                    let d = (dx * dx + dz * dz).sqrt();
                    side = side.min(level + 1 + ((d - 1.0) * 3.4 + 2.4 * rnd(x, z, 95)) as i32);
                    if d < 1.5 {
                        hold = hold.max(level + 1);
                    }
                }
                let in_bore = bore.contains(&(x, z));
                if !in_bore && hold == i32::MIN && side >= g.0 {
                    continue; // untouched mountain
                }
                let Some(c) = self.col_mut(x, z, ground) else {
                    continue;
                };
                if in_bore {
                    // The mouth of the bore keeps a roof; the cleft is cut down to it.
                    let roof = side.max(l + 6);
                    if roof < g.0 {
                        c.stamps.push((roof + 1, g.0 + 1, Cell::Air));
                    }
                    continue;
                }
                if c.water.is_some() {
                    continue;
                }
                let side = side.max(hold);
                if g.0 > side {
                    c.stamps.push((side + 1, g.0 + 1, Cell::Air));
                }
                if hold > i32::MIN {
                    let rock = if rnd(x, z, 94) < 0.35 {
                        "mossy_cobble"
                    } else {
                        "stone"
                    };
                    c.stamps.push((
                        g.0.min(surf) - 6,
                        side.min(hold + (2.6 * rnd(x, z, 78)) as i32),
                        Cell::Block(rock),
                    ));
                }
            }
        }
    }

    /// Record "this column is `e` blocks outside water of level `surf`" with its bank shape, if it beats what is there.
    #[allow(clippy::too_many_arguments)]
    fn shore(
        &mut self,
        x: i32,
        z: i32,
        e: f64,
        surf: i32,
        depth_here: i32,
        trail: bool,
        ground: &dyn Fn(i32, i32) -> Option<GroundCol>,
    ) {
        let Some(g) = ground(x, z) else { return };
        let Some(c) = self.col_mut(x, z, ground) else {
            return;
        };
        if e >= c.e && !(e <= 0.0 && c.water.is_none()) {
            return;
        }
        if e <= 0.0 {
            c.e = e;
            c.land = None;
            let r = rnd(x, z, 90);
            c.water = Some(Water {
                surf,
                bed: surf - depth_here,
            });
            let _ = r;
            return;
        }
        if c.water.is_some() {
            return;
        }
        c.e = e;
        let t = smooth01(e / BANK);
        let base = (surf + 1) as f64;
        let top = (base + (g.0 as f64 - base) * t + 0.5).floor() as i32;
        let r = rnd(x, z, 91);
        let in_trail = trail && (TRAIL_FROM..TRAIL_TO).contains(&e);
        let surface = if in_trail {
            Cell::Block("gravel")
        } else if e < 1.6 {
            Cell::Block(if r < 0.6 { "sand" } else { "gravel" })
        } else if e < 3.0 && r < 0.35 {
            Cell::Block("gravel")
        } else if top == g.0 {
            g.1
        } else {
            Cell::Hook(&GARDEN_TURF)
        };
        let above = if in_trail {
            Cell::Air
        } else if e < 4.0 {
            let q = rnd(x, z, 92);
            // Reeds crowd the waterline, then thin out.
            let reed = 0.34 - e * 0.07;
            if q < reed {
                Cell::Block("tall_grass")
            } else if q < reed + 0.07 {
                Cell::Block("fern")
            } else if q < reed + 0.085 {
                Cell::Block("flower_blue")
            } else {
                Cell::Air
            }
        } else if top == g.0 {
            g.2
        } else {
            Cell::Air
        };
        c.land = Some(Land {
            top,
            surface,
            above,
        });
    }

    fn lake(
        &mut self,
        _i: usize,
        l: &LakeSpec,
        s: &LakeShape,
        surf: i32,
        ground: &dyn Fn(i32, i32) -> Option<GroundCol>,
    ) {
        let reach = l.rx.max(l.rz) * 1.35 + BANK + 2.0;
        let (x0, x1) = (
            (l.c.0 - reach).floor() as i32,
            (l.c.0 + reach).ceil() as i32,
        );
        let (z0, z1) = (
            (l.c.1 - reach).floor() as i32,
            (l.c.1 + reach).ceil() as i32,
        );
        for z in z0..=z1 {
            for x in x0..=x1 {
                let (e, rn) = s.probe(x, z);
                if e > BANK {
                    continue;
                }
                let depth = if e <= 0.0 {
                    ((l.depth as f64) * (1.0 - rn * rn) * 1.15 + 0.5)
                        .floor()
                        .max(1.0) as i32
                } else {
                    0
                };
                self.shore(x, z, e, surf, depth, l.trail, ground);
            }
        }
    }

    fn river(
        &mut self,
        r: &RiverSpec,
        samples: &[(f64, f64)],
        levels: &[i32],
        ground: &dyn Fn(i32, i32) -> Option<GroundCol>,
    ) {
        let n = samples.len();
        let hw_at = |i: usize| -> f64 {
            let t = i as f64 / n.max(2) as f64;
            r.hw.0
                + (r.hw.1 - r.hw.0) * t
                + 0.9 * (noise1(i as f64 / 9.0, 4096, r.salt) * 2.0 - 1.0)
        };
        // nearest sample per column by "e" = distance outside the water edge at that sample
        let mut best: BTreeMap<(i32, i32), (f64, usize, f64)> = BTreeMap::new();
        for (i, &p) in samples.iter().enumerate() {
            let hw = hw_at(i);
            let rad = (hw + BANK + 1.0).ceil() as i32;
            let (cx, cz) = (p.0.floor() as i32, p.1.floor() as i32);
            for z in cz - rad..=cz + rad {
                for x in cx - rad..=cx + rad {
                    let d = dist((x as f64, z as f64), p);
                    let e = d - hw;
                    if e > BANK {
                        continue;
                    }
                    let b = best.entry((x, z)).or_insert((f64::MAX, 0, 0.0));
                    if e < b.0 {
                        *b = (e, i, d / hw);
                    }
                }
            }
        }
        for ((x, z), (e, i, dn)) in best {
            let depth = if e <= 0.0 {
                ((r.depth as f64) * (1.0 - dn * dn) + 0.5).floor().max(1.0) as i32
            } else {
                0
            };
            self.shore(x, z, e, levels[i], depth, r.trail, ground);
        }
        // Footbridges: a plank deck three wide across the water, rails, and gravel approaches.
        for &f in r.bridges {
            let want = ((n as f64 * f) as usize).clamp(2, n - 3);
            // Cross where the water is level: never over a step, where the river is a fall.
            let calm = |i: usize| {
                let (lo, hi) = (i.saturating_sub(9), (i + 9).min(n - 1));
                levels[lo] == levels[hi]
            };
            let i = (0..60)
                .flat_map(|d| [want + d, want.saturating_sub(d)])
                .find(|&i| i >= 2 && i + 3 < n && calm(i))
                .unwrap_or(want);
            let (p, t) = (samples[i], tangent(samples, i));
            let nrm = (-t.1, t.0);
            let reach = hw_at(i) + 3.5;
            let deck = levels[i] + 1;
            let mut k = -reach - 7.0;
            while k <= reach + 7.0 {
                let on_deck = k.abs() <= reach;
                for b in -1i32..=1 {
                    let q = (
                        p.0 + nrm.0 * k + t.0 * b as f64,
                        p.1 + nrm.1 * k + t.1 * b as f64,
                    );
                    let (x, z) = (q.0.floor() as i32, q.1.floor() as i32);
                    self.deck_cell(x, z, deck, b.abs() == 1 && on_deck, on_deck, ground);
                }
                k += 0.5;
            }
        }
    }

    /// A plank cell at `deck` (and a rail above it), filling under it and clearing over it where the ground is off level.
    fn deck_cell(
        &mut self,
        x: i32,
        z: i32,
        deck: i32,
        rail: bool,
        plank: bool,
        ground: &dyn Fn(i32, i32) -> Option<GroundCol>,
    ) {
        let Some(c) = self.col_mut(x, z, ground) else {
            return;
        };
        if c.span {
            return; // the ridge river's own walkway carries on from here
        }
        let top = c.land.map(|l| l.top).unwrap_or(c.old);
        if c.water.is_some() {
            if plank {
                c.stamps.push((deck, deck, Cell::Block("plank")));
                c.stamps.push((
                    deck + 1,
                    deck + 3,
                    if rail {
                        Cell::Block("plank_fence")
                    } else {
                        Cell::Air
                    },
                ));
                if rail {
                    c.stamps.push((deck + 2, deck + 3, Cell::Air));
                }
            }
            return;
        }
        if plank {
            if top < deck {
                c.stamps.push((top + 1, deck - 1, Cell::Hook(&GARDEN_SOIL)));
            }
            c.stamps.push((deck, deck, Cell::Block("plank")));
            c.stamps.push((deck + 1, deck + 3, Cell::Air));
            if rail {
                c.stamps
                    .push((deck + 1, deck + 1, Cell::Block("plank_fence")));
            }
        } else {
            // Gravel approach: a path that meets the ground at its own height.
            let l = c.land.get_or_insert(Land {
                top,
                surface: Cell::Block("gravel"),
                above: Cell::Air,
            });
            l.surface = Cell::Block("gravel");
            l.above = Cell::Air;
        }
    }

    fn dock(
        &mut self,
        s: &LakeShape,
        dir: (f64, f64),
        surf: i32,
        ground: &dyn Fn(i32, i32) -> Option<GroundCol>,
    ) {
        let l = (dir.0 * dir.0 + dir.1 * dir.1).sqrt();
        let d = (dir.0 / l, dir.1 / l);
        // March out from the centre against the dock's direction until we leave the water: that is the shore.
        let mut t = 0.0;
        while t < 90.0 {
            let (x, z) = (
                (s.c.0 - d.0 * t).floor() as i32,
                (s.c.1 - d.1 * t).floor() as i32,
            );
            if s.probe(x, z).0 > 0.0 {
                break;
            }
            t += 0.5;
        }
        let start = (s.c.0 - d.0 * (t + 3.0), s.c.1 - d.1 * (t + 3.0));
        let n = (-d.1, d.0);
        let deck = surf + 1;
        let len = 13.0;
        let mut k = 0.0;
        while k <= len {
            for w in [-0.5, 0.5] {
                let q = (start.0 + d.0 * k + n.0 * w, start.1 + d.1 * k + n.1 * w);
                let (x, z) = (q.0.floor() as i32, q.1.floor() as i32);
                self.deck_cell(x, z, deck, false, true, ground);
            }
            k += 0.5;
        }
        // Pilings every 3 blocks on both edges and a lantern on the last one.
        let mut k = 0.0;
        while k <= len {
            for w in [-1.0, 1.0] {
                let q = (start.0 + d.0 * k + n.0 * w, start.1 + d.1 * k + n.1 * w);
                let (x, z) = (q.0.floor() as i32, q.1.floor() as i32);
                let last = k + 3.0 > len;
                if let Some(c) = self.col_mut(x, z, ground) {
                    if let Some(wt) = c.water.filter(|_| !c.span) {
                        c.stamps
                            .push((wt.bed + 1, deck + 1, Cell::Block("plank_fence")));
                        if last {
                            c.stamps.push((deck + 2, deck + 2, Cell::Block("lantern")));
                        }
                    }
                }
            }
            k += 3.0;
        }
    }

    fn aqueduct(
        &mut self,
        s: &[(f64, f64)],
        levels: &[i32],
        start_lake: &LakeShape,
        end_lake: &LakeShape,
        _end_surf: i32,
        ground: &dyn Fn(i32, i32) -> Option<GroundCol>,
    ) {
        // Stop at the first sample whose cell is in the end lake's water.
        let mut n = s.len();
        for (i, p) in s.iter().enumerate() {
            if end_lake.probe(p.0.floor() as i32, p.1.floor() as i32).0 <= 0.0 {
                n = i;
                break;
            }
        }
        let n = n.max(8);
        // Begin at the reservoir's shore: samples inside its water are the lake itself, so the channel opens straight
        // out of the lake with no wall or floor across the mouth.
        let mut i0 = 0;
        while i0 + 8 < n
            && start_lake
                .probe(s[i0].0.floor() as i32, s[i0].1.floor() as i32)
                .0
                <= 0.0
        {
            i0 += 1;
        }
        let mut best: BTreeMap<(i32, i32), (f64, usize)> = BTreeMap::new();
        for (i, &p) in s[..n].iter().enumerate().skip(i0) {
            let (cx, cz) = (p.0.floor() as i32, p.1.floor() as i32);
            for z in cz - 5..=cz + 5 {
                for x in cx - 5..=cx + 5 {
                    let d = dist((x as f64, z as f64), p);
                    if d <= AQ_OUTER {
                        let b = best.entry((x, z)).or_insert((f64::MAX, 0));
                        if d < b.0 {
                            *b = (d, i);
                        }
                    }
                }
            }
        }
        // A weir: within two samples of a step in the water level, or of either end, the parapet rises into posts.
        let heavy = |i: usize| {
            i <= i0 + 4
                || i + 6 >= n
                || (i.saturating_sub(2)..=(i + 2).min(n - 1))
                    .any(|j| j + 1 < n && levels[j] != levels[j + 1])
        };
        for ((x, z), (d, i)) in best {
            let surf = levels[i];
            let Some(g) = ground(x, z) else { continue };
            let top = g.0;
            let Some(c) = self.col_mut(x, z, ground) else {
                continue;
            };
            if c.water.is_some() {
                continue; // a lake's own water (the mouth, or the far shore): the channel does not build over it
            }
            c.land = None;
            let moss = rnd(x, z, 95) < 0.3;
            let brick = Cell::Block(if moss {
                "mossy_stone_brick"
            } else {
                "stone_brick"
            });
            let plain = Cell::Block("stone_brick");
            let clear_to = top.max(surf) + 6;
            // Across a weir the floor reaches down to the lower water, so nothing leaks sideways under the deck.
            let lo = [i.saturating_sub(1), i, (i + 1).min(n - 1)]
                .iter()
                .map(|&j| levels[j])
                .min()
                .unwrap()
                - 4;
            let post = i % 7 == 0 || heavy(i);
            let gate = i > i0 && i <= i0 + 4;
            if d <= 1.5 {
                // Its water is a water column like any other, so `settle` makes the steps and the spill into falls.
                // Two deep, on a floor of three courses.
                c.stamps.push((lo, surf - 2, plain));
                c.water = Some(Water {
                    surf,
                    bed: surf - 2,
                });
                c.e = -1.0;
                c.span = true;
                if gate && i == i0 + 2 {
                    // The sluice lintel: an arch of dressed stone over the mouth.
                    c.stamps.push((surf + 3, surf + 4, plain));
                    c.stamps
                        .push((surf + 5, surf + 5, Cell::Block("stone_brick_slab")));
                }
            } else if d <= 2.5 {
                // The walkway beside the water, level with it, so a player can follow the aqueduct on foot.
                c.stamps.push((surf + 1, clear_to, Cell::Air));
                c.stamps.push((lo, surf - 1, plain));
                c.stamps.push((surf, surf, brick));
                if gate && i == i0 + 2 {
                    c.stamps.push((surf + 3, surf + 4, plain));
                }
            } else if d <= 3.25 {
                // The parapet: a course and a cap, or a post with a lantern at the weirs and every few blocks.
                c.stamps.push((surf + 1, clear_to, Cell::Air));
                c.stamps.push((lo, surf + 1, brick));
                if gate {
                    c.stamps.push((surf + 2, surf + 4, plain));
                    c.stamps.push((surf + 5, surf + 5, Cell::Block("lantern")));
                } else if post {
                    c.stamps.push((surf + 2, surf + 3, plain));
                    c.stamps.push((
                        surf + 4,
                        surf + 4,
                        if i % 14 == 0 || heavy(i) {
                            Cell::Block("lantern")
                        } else {
                            Cell::Block("stone_brick_slab")
                        },
                    ));
                } else {
                    c.stamps
                        .push((surf + 2, surf + 2, Cell::Block("stone_brick_slab")));
                }
                // The inner cornice: a half course stepped under the parapet.
                if top < surf - 5 {
                    c.stamps
                        .push((surf - 5, surf - 5, Cell::Block("stone_brick_slab_top")));
                }
            } else {
                // The outer ledge: the cornice's second step, hanging off the deck's lower edge.
                if top < surf - 4 {
                    c.stamps
                        .push((surf - 4, surf - 4, Cell::Block("stone_brick_slab_top")));
                }
                continue;
            }
            // What carries it: piers, arches between them, or solid fill when it is low.
            let free = surf - 5 - top;
            if free >= 1 {
                let m = (i as i32).rem_euclid(AQ_PERIOD);
                let pier = free < 4 || m < 2;
                // Airy: a pier is two pillars under the walkways with the middle left open, tied by a crossbeam
                // three blocks under the floor.
                let mut open = if pier && free >= 6 && d <= 1.5 {
                    free - 3
                } else if pier {
                    0
                } else {
                    // arch opening height at this position along the span
                    let drop = [2, 1, 0, 0, 0, 1, 2][(m - 2) as usize];
                    (free - 1 - drop).max(0)
                };
                // A path under the aqueduct keeps three blocks of headroom, even through a pier.
                if free >= 3 && crate::garden_layout::is_walkway(x, z) {
                    open = open.max(3.min(free - 1));
                }
                let fill_lo = top + 1 + open;
                if fill_lo <= surf - 5 {
                    if open > 0 && !pier {
                        // The soffit course is dressed stone, so the arch reads as a ring.
                        c.stamps.push((fill_lo, fill_lo, Cell::Block("stone")));
                        if fill_lo < surf - 5 {
                            c.stamps.push((fill_lo + 1, surf - 5, brick));
                        }
                    } else if open > 0 {
                        // The crossbeam between the pillars.
                        c.stamps.push((fill_lo, surf - 5, Cell::Block("stone")));
                    } else {
                        // A pier stands on a two-course plinth of grey stone, banded with a dressed course every
                        // fifth block and mossy near the ground, so the shaft is never one flat grey.
                        c.stamps.push((top + 1, surf - 5, brick));
                        for y in top + 3..=surf - 5 {
                            if (y - top) % 5 == 0 {
                                c.stamps.push((y, y, Cell::Block("stone")));
                            } else if y <= top + 5 && rnd(x + y * 31, z, 96) < 0.4 {
                                c.stamps.push((y, y, Cell::Block("mossy_stone_brick")));
                            }
                        }
                        c.stamps.push((top + 1, top + 2, Cell::Block("stone")));
                    }
                }
            }
        }
        // Weir stairs: at each step in the water, a gap in the parapet and a flight of cantilevered treads on the
        // outside, one block down per tread, rejoining the lower walkway through a second gap.
        for j in i0 + 2..n.saturating_sub(8) {
            if levels[j] == levels[j + 1] {
                continue;
            }
            let drop = levels[j] - levels[j + 1];
            self.weirs
                .push((s[j].0 as i32, s[j].1 as i32, levels[j], drop));
            let t = tangent(s, j);
            let nrm = (-t.1, t.0);
            let at = |i: usize, dn: f64, dt: f64| -> (i32, i32) {
                (
                    (s[i].0 + nrm.0 * dn + t.0 * dt).round() as i32,
                    (s[i].1 + nrm.1 * dn + t.1 * dt).round() as i32,
                )
            };
            let mut put = |net: &mut Self, (x, z): (i32, i32), lo: i32, hi: i32, clear: i32| {
                if ground(x, z).is_none() {
                    return;
                }
                if let Some(c) = net.col_mut(x, z, ground) {
                    if c.water.is_none() {
                        c.stamps.push((hi + 1, clear, Cell::Air));
                        c.stamps.push((lo, hi, Cell::Block("stone_brick")));
                    }
                }
            };
            // Upper gap: from the walkway out across the parapet and ledge, one sample before the step.
            let (hi_y, lo_y) = (levels[j], levels[j + 1]);
            for dn in [2.0, 3.0, 4.0, 5.0] {
                put(self, at(j - 1, dn, 0.0), hi_y - 1, hi_y, hi_y + 4);
            }
            // The flight, one tread per block of drop, along the outside.
            for k in 1..=drop {
                let y = hi_y - k;
                for dn in [5.0, 6.0] {
                    put(self, at(j, dn, k as f64), y - 1, y, hi_y + 4);
                }
            }
            // Lower gap, back in to the lower walkway.
            for dn in [2.0, 3.0, 4.0, 5.0, 6.0] {
                put(
                    self,
                    at((j + drop as usize + 1).min(n - 1), dn, 0.0),
                    lo_y - 1,
                    lo_y,
                    lo_y + 4,
                );
            }
        }
        // The spill into the lake is not drawn here: the channel's last column is a water column, so `settle` makes the
        // lake columns beside it a fall.
        let surf = levels[n - 1];
        self.aqueduct = (levels[0], surf, n);
        self.spill = (s[n - 1].0 as i32, s[n - 1].1 as i32, surf);
    }

    /// Turn the water into the state the fluid rules settle to (`terrane_core::fluid`), so nothing creeps when an edit
    /// wakes it: where water pours over a drop into a lower neighbour, that neighbour's cells above its surface are a
    /// fall (7 at the top, 8 below), and where water reaches the island's edge it falls off as a column to the world
    /// floor (y 0, with solid below) and spreads there in a small pad (amount 8 minus the steps from the column).
    fn settle(&mut self, ground: &dyn Fn(i32, i32) -> Option<GroundCol>) {
        let surfs: BTreeMap<(i32, i32), i32> = self
            .cols
            .iter()
            .filter_map(|(&k, c)| c.water.map(|w| (k, w.surf)))
            .collect();
        for (&(x, z), &surf) in &surfs {
            let up = [(1, 0), (-1, 0), (0, 1), (0, -1)]
                .iter()
                .filter_map(|&(dx, dz)| surfs.get(&(x + dx, z + dz)).copied())
                .max();
            if let Some(u) = up.filter(|&u| u > surf) {
                self.cols.get_mut(&(x, z)).unwrap().fall = Some(u);
            }
        }
        // Water leaving the island: every void neighbour of a water column is the head of a fall to the floor.
        let mut tails: BTreeMap<(i32, i32), i32> = BTreeMap::new();
        for (&(x, z), &surf) in &surfs {
            for (dx, dz) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                let (nx, nz) = (x + dx, z + dz);
                if ground(nx, nz).is_none() && !surfs.contains_key(&(nx, nz)) {
                    let e = tails.entry((nx, nz)).or_insert(surf);
                    *e = (*e).max(surf);
                }
            }
        }
        let mut pad: BTreeMap<(i32, i32), usize> = BTreeMap::new();
        for (&(x, z), &top) in &tails {
            let v = self.void.entry((x, z)).or_default();
            v.push((0, top - 1, flow(8)));
            v.push((top, top, flow(7)));
            self.tails.push((x, z, top));
            for dz in -7i32..=7 {
                for dx in -7i32..=7 {
                    let k = dx.abs() + dz.abs();
                    if k <= 7 {
                        let a = pad.entry((x + dx, z + dz)).or_insert(0);
                        *a = (*a).max(8 - k as usize);
                    }
                }
            }
        }
        for ((x, z), a) in pad {
            if !tails.contains_key(&(x, z)) {
                self.void.entry((x, z)).or_default().push((0, 0, flow(a)));
            }
        }
    }

    /// A dressed-stone quay round a lake: a coping course along the lake's edge where the shore is near the water's
    /// level, with a post and a lantern now and then. Mountain sides, docks and trails are left alone.
    fn quay(&mut self, shape: &LakeShape, surf: i32, salt: u64) {
        let keys: Vec<(i32, i32)> = self.cols.keys().copied().collect();
        for (x, z) in keys {
            let e = shape.probe(x, z).0;
            if e <= 0.0 || e > 1.4 {
                continue;
            }
            let c = self.cols.get_mut(&(x, z)).unwrap();
            if c.water.is_some() || !c.stamps.is_empty() {
                continue;
            }
            let Some(l) = c.land else { continue };
            if l.top < surf || l.top > surf + 2 {
                continue;
            }
            let moss = rnd(x, z, salt) < 0.3;
            let brick = Cell::Block(if moss {
                "mossy_stone_brick"
            } else {
                "stone_brick"
            });
            c.stamps.push((l.top - 2, l.top, brick));
            let r = rnd(x, z, salt + 1);
            if r < 0.1 {
                c.stamps
                    .push((l.top + 1, l.top + 2, Cell::Block("stone_brick")));
                c.stamps.push((
                    l.top + 3,
                    l.top + 3,
                    if r < 0.04 {
                        Cell::Block("lantern")
                    } else {
                        Cell::Block("stone_brick_slab")
                    },
                ));
            } else {
                c.stamps.push((l.top + 1, l.top + 1, Cell::Air));
            }
        }
    }

    /// Boulders standing in the shallows: round `ring` (centre, from, to) around a point, or inside a lake's edge
    /// band. Never beside a fall, so the fall's pool stays water.
    fn boulders(
        &mut self,
        ring: Option<((f64, f64), f64, f64)>,
        shore: Option<(&LakeShape, f64)>,
        salt: u64,
    ) {
        let falls: Vec<(i32, i32)> = self
            .cols
            .iter()
            .filter(|(_, c)| c.fall.is_some())
            .map(|(&k, _)| k)
            .collect();
        let keys: Vec<(i32, i32)> = self.cols.keys().copied().collect();
        for (x, z) in keys {
            let c = &self.cols[&(x, z)];
            let Some(w) = c.water else { continue };
            if c.fall.is_some() || !c.stamps.is_empty() || w.surf - w.bed < 2 {
                continue;
            }
            let ok = match (ring, shore) {
                (Some((p, a, b)), _) => {
                    let d = dist((x as f64, z as f64), p);
                    d >= a && d <= b && rnd(x, z, salt) < 0.07
                }
                (_, Some((l, e))) => {
                    let pe = l.probe(x, z).0;
                    pe <= 0.0 && pe >= e && rnd(x, z, salt) < 0.08
                }
                _ => false,
            };
            if !ok
                || falls
                    .iter()
                    .any(|f| (f.0 - x).abs() <= 3 && (f.1 - z).abs() <= 3)
            {
                continue;
            }
            let tall = 1 + (rnd(x, z, salt + 1) * 2.0) as i32;
            let rock = if rnd(x, z, salt + 2) < 0.4 {
                Cell::Block("andesite")
            } else {
                Cell::Block("stone")
            };
            let col = self.cols.get_mut(&(x, z)).unwrap();
            col.stamps.push((w.bed, w.surf + tall - 1, rock));
        }
    }

    /// Wall every body of water in: any dry neighbour of a water column is raised to at least the water's surface plus
    /// one, so no water sits above open air (the overlapping sources of two rivers, or a stream cut into a slope, can
    /// leave a low bank). Stream ends opening into a rim fall are left open on purpose.
    fn seal(&mut self, ground: &dyn Fn(i32, i32) -> Option<GroundCol>) {
        let waters: Vec<((i32, i32), i32, i32)> = self
            .cols
            .iter()
            .filter_map(|(&k, c)| c.water.map(|w| (k, c.fall.unwrap_or(w.surf), w.bed)))
            .collect();
        for ((x, z), surf, bed) in waters {
            for (dx, dz) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                let (nx, nz) = (x + dx, z + dz);
                let Some(c) = self.col_mut(nx, nz, ground) else {
                    continue;
                };
                if c.water.is_some() {
                    continue;
                }
                if !c.stamps.is_empty() {
                    // A structure stands here (a pier, a wall, a deck): plug whatever it leaves open up to the level.
                    // Only as low as the water itself reaches: an aqueduct's arches stand under its channel.
                    let from = (c.land.map_or(c.old, |l| l.top) + 1).max(bed);
                    for y in from..=surf {
                        // Carved air does not hold water in; a plug goes last so it beats such a carve.
                        let held = c
                            .stamps
                            .iter()
                            .any(|&(lo, hi, cell)| y >= lo && y <= hi && cell != Cell::Air);
                        if !held {
                            c.stamps.push((y, y, Cell::Block("stone_brick")));
                        }
                    }
                    continue;
                }
                let top = c.land.map_or(c.old, |l| l.top);
                if top > surf {
                    continue;
                }
                let old = c.old;
                let mut l = c.land.unwrap_or(Land {
                    top,
                    surface: Cell::Block("gravel"),
                    above: Cell::Air,
                });
                l.top = surf + 1;
                l.above = Cell::Air;
                if l.top > old {
                    l.surface = Cell::Block("gravel");
                }
                c.land = Some(l);
            }
        }
    }

    /// Trails that lie across a footprint must not be left half-buried: nothing more to do yet, but the hook keeps the
    /// order of passes explicit (water, structures, then trails).

    /// Whether the module holds any cell in this column, over the island or over open void.
    pub fn touches(&self, x: i32, z: i32) -> bool {
        self.void.contains_key(&(x, z)) || self.cols.contains_key(&(x, z))
    }

    /// Every settled fall inside the island: (x, z, surface of the pool at its foot, top of the fall).
    pub fn falls(&self) -> Vec<(i32, i32, i32, i32)> {
        self.cols
            .iter()
            .filter_map(|(&(x, z), c)| Some((x, z, c.water?.surf, c.fall?)))
            .collect()
    }

    /// A one-line description of what the module holds at a column, for the debugging tools.
    pub fn describe(&self, x: i32, z: i32) -> String {
        match self.cols.get(&(x, z)) {
            None => "none".into(),
            Some(c) => format!(
                "old {} bot {} e {:.1} water {:?} fall {:?} land {:?} stamps {}",
                c.old,
                c.bot,
                c.e,
                c.water,
                c.fall,
                c.land.map(|l| l.top),
                c.stamps.len()
            ),
        }
    }

    /// The footprint kind at a column, if the water module touches it.
    pub fn kind(&self, x: i32, z: i32) -> Option<Kind> {
        let c = self.cols.get(&(x, z))?;
        if !c.stamps.is_empty() {
            return Some(Kind::Structure);
        }
        if c.water.is_some() {
            return Some(Kind::Water);
        }
        match c.land?.surface {
            Cell::Block("gravel") if c.e >= TRAIL_FROM && c.e < TRAIL_TO => Some(Kind::Trail),
            _ => Some(Kind::Bank),
        }
    }

    pub fn overlay(&self, x: i32, y: i32, z: i32) -> Option<Cell> {
        if let Some(v) = self.void.get(&(x, z)) {
            for &(lo, hi, cell) in v.iter().rev() {
                if y >= lo && y <= hi {
                    return Some(cell);
                }
            }
        }
        let c = self.cols.get(&(x, z))?;
        for &(lo, hi, cell) in c.stamps.iter().rev() {
            if y >= lo && y <= hi {
                return Some(cell);
            }
        }
        if let Some(w) = c.water {
            return if y == w.bed {
                let r = rnd(x, z, 93);
                Some(Cell::Block(if w.surf - w.bed <= 1 || r < 0.5 {
                    "sand"
                } else if r < 0.8 {
                    "gravel"
                } else {
                    "clay"
                }))
            } else if y > w.bed && y <= w.surf {
                Some(Cell::Block("water"))
            } else if let Some(top) = c.fall.filter(|&t| y > w.surf && y <= t) {
                // A settled fall: the top cell is fed sideways (7), every cell under it is falling water (8).
                Some(flow(if y == top { 7 } else { 8 }))
            } else if let Some(roof) = c.roof.filter(|_| y > w.surf) {
                (y <= roof).then_some(Cell::Air)
            } else if y > w.surf && y <= c.old.max(c.fall.unwrap_or(0)).max(w.surf) + 3 {
                Some(Cell::Air)
            } else if y < w.bed && y > c.old && !c.span {
                // Water held above the old ground (a lake on a levee): solid under the bed.
                Some(if y >= w.bed - 2 {
                    Cell::Hook(&GARDEN_SOIL)
                } else {
                    Cell::Block("stone")
                })
            } else if y < w.bed && y >= w.bed - 6 && y < c.bot && !c.span {
                Some(Cell::Block("stone"))
            } else {
                None
            };
        }
        let l = c.land?;
        if y > l.top {
            if y == l.top + 1 {
                return Some(l.above);
            }
            return if y <= c.old.max(l.top) + 3 {
                Some(Cell::Air)
            } else {
                None
            };
        }
        if y == l.top {
            return Some(l.surface);
        }
        if y > c.old {
            // raised ground: soil under the surface
            return Some(Cell::Hook(&GARDEN_SOIL));
        }
        // Dug-down ground over a thin column: fill so nothing hangs over void.
        if y < c.bot && y >= l.top - 6 {
            return Some(if y >= l.top - 3 {
                Cell::Hook(&GARDEN_SOIL)
            } else {
                Cell::Block("stone")
            });
        }
        None
    }
}

/// Resampled course of a river and its water level at each sample (never rising, dropping in whole blocks).
const FLOW: [&str; 8] = [
    "flowing_water_1",
    "flowing_water_2",
    "flowing_water_3",
    "flowing_water_4",
    "flowing_water_5",
    "flowing_water_6",
    "flowing_water_7",
    "flowing_water_8",
];
/// Flowing water of amount 1 to 8 as a cell.
fn flow(amount: usize) -> Cell {
    Cell::Block(FLOW[amount - 1])
}

/// A lake level that is never exactly one block under its inflow: that would be a step the fluid cannot settle.
fn no_single_step(want: i32, inflow: i32) -> i32 {
    let s = want.min(inflow);
    if inflow - s == 1 {
        inflow
    } else {
        s
    }
}

fn river_levels(
    r: &RiverSpec,
    start: Option<i32>,
    ground: &dyn Fn(i32, i32) -> Option<GroundCol>,
) -> (Vec<(f64, f64)>, Vec<i32>) {
    let s = spline(r.pts, 1.0);
    // Samples past the island's edge take the last ground seen, so the level there is not dragged to the plain.
    let mut seen = garden_layout::GROUND_Y;
    let g: Vec<i32> = s
        .iter()
        .map(|p| {
            if let Some(c) = ground(p.0.floor() as i32, p.1.floor() as i32) {
                seen = c.0;
            }
            seen
        })
        .collect();
    let n = s.len();
    let mut out = Vec::with_capacity(n);
    let mut prev = start.unwrap_or(g[0] - 1);
    let first = prev;
    let mut last_drop = 0usize;
    for i in 0..n {
        let (lo, hi) = (i.saturating_sub(6), (i + 6).min(n - 1));
        let avg = g[lo..=hi].iter().sum::<i32>() / (hi - lo + 1) as i32;
        // Flat ground still gets a gentle fall (1 block per 45), so the river cuts a shallow bed rather than pooling.
        let raw = (avg - 1).min(first - (i / 45) as i32);
        let drop = prev - raw;
        // Steps are at least 2 blocks: a 1-block step cannot be a settled fall (it would creep over the pool).
        if i > 0 && drop >= 2 && (drop >= 3 || i - last_drop >= 4) {
            prev = raw;
            last_drop = i;
        }
        out.push(prev);
    }
    (s, out)
}

fn default_ground(x: i32, z: i32) -> Option<GroundCol> {
    let c = garden_layout::column(x, z)?;
    Some((c.top, c.surface, c.above, c.bottom))
}

/// The Garden's water, built on first use from the layout's ground.
pub fn network() -> &'static Network {
    static NET: OnceLock<Network> = OnceLock::new();
    NET.get_or_init(|| Network::build(&default_ground))
}

/// `Some(cell)` where the water module replaces the layout's cell at (`x`, `y`, `z`); `None` to leave it.
pub fn overlay(x: i32, y: i32, z: i32) -> Option<Cell> {
    let o = network().overlay(x, y, z);
    // A path keeps two blocks of headroom where a bank, fill or pier would bury it: the water module never walls a
    // walkway in (21 Dec). Water itself is left alone (a ford is a path cell with water over it).
    let solid = match o {
        Some(Cell::Block(n)) => n != "water",
        Some(Cell::Hook(h)) => !h.want.contains("water") && !h.want.contains("flow"),
        _ => false,
    };
    // Never next to water: a carved bank would let it creep (the settle test).
    let wet = |o: Option<Cell>| match o {
        Some(Cell::Block(n)) => n == "water",
        Some(Cell::Hook(h)) => h.want.contains("water") || h.want.contains("flow"),
        _ => false,
    };
    if solid
        && garden_layout::is_walkway(x, z)
        && ![(1, 0), (-1, 0), (0, 1), (0, -1)]
            .iter()
            .any(|&(dx, dz)| wet(network().overlay(x + dx, y, z + dz)))
    {
        if let Some(g) = garden_layout::ground_top(x, z) {
            if y == g + 1 || y == g + 2 {
                return Some(Cell::Air);
            }
        }
    }
    o
}

/// The Garden's cell with the water applied: what the world should be built from.
pub fn cell(x: i32, y: i32, z: i32) -> Cell {
    overlay(x, y, z).unwrap_or_else(|| garden_layout::cell(x, y, z))
}

/// What the water module does to this column, if anything. Other generators should leave these columns alone.
pub fn footprint(x: i32, z: i32) -> Option<Kind> {
    network().kind(x, z)
}

/// The fluid rules (`terrane_core::fluid`) run over the Garden's water to see whether it is already settled: every
/// cell that would change when an edit wakes it. Empty means no water creeps, floats or spills. Returns
/// (cell, id now, id after), for the water the module generates (its columns, falls and tails).
pub fn unsettled() -> Vec<([i32; 3], u16, u16)> {
    settle_check(false)
}

/// The same check over every water cell in the whole Garden, the layout's own ponds and ditches included.
pub fn unsettled_island() -> Vec<([i32; 3], u16, u16)> {
    settle_check(true)
}

fn settle_check(whole_island: bool) -> Vec<([i32; 3], u16, u16)> {
    use std::collections::BTreeMap as Map;
    use terrane_core::block::{Block, AIR, FLOW_BASE};
    struct World {
        now: Map<[i32; 3], u16>,
        was: Map<[i32; 3], u16>,
    }
    fn id_of(c: Cell) -> u16 {
        let has = |b: &str| crate::blocks::REGISTRY.id_of(b).is_some();
        match c {
            Cell::Air => AIR,
            other => match other.name(&has) {
                None => AIR,
                Some("water") => Block::Water as u16,
                Some(n) if n.starts_with("flowing_water_") => {
                    FLOW_BASE + (n.as_bytes()[n.len() - 1] - b'1') as u16
                }
                Some(_) => 1,
            },
        }
    }
    impl terrane_core::fluid::Cells for World {
        fn block(&mut self, p: [i32; 3]) -> u16 {
            if let Some(&b) = self.now.get(&p) {
                return b;
            }
            let b = if p[1] < 0 {
                1
            } else {
                id_of(cell(p[0], p[1], p[2]))
            };
            self.was.insert(p, b);
            b
        }
        fn put(&mut self, p: [i32; 3], b: u16) {
            let _ = self.block(p);
            self.now.insert(p, b);
        }
    }
    let n = network();
    let mut w = World {
        now: Map::new(),
        was: Map::new(),
    };
    let mut fluid = terrane_core::fluid::Fluid::new();
    let mut keys: Vec<(i32, i32)> = n.cols.keys().chain(n.void.keys()).copied().collect();
    if whole_island {
        let h = garden_layout::BORDER_HALF;
        keys = (-h..=h)
            .flat_map(|z| (-h..=h).map(move |x| (x, z)))
            .collect();
    }
    for (x, z) in keys {
        for y in 0..=garden_layout::TOP_Y {
            let c = if whole_island {
                cell(x, y, z)
            } else {
                n.overlay(x, y, z).unwrap_or(Cell::Air)
            };
            if terrane_core::block::is_water(id_of(c)) {
                fluid.touch([x, y, z]);
            }
        }
    }
    fluid.settle(&mut w);
    w.now
        .iter()
        .filter_map(|(&p, &b)| {
            let was = *w.was.get(&p).unwrap_or(&AIR);
            (was != b).then_some((p, was, b))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn is_water(c: Cell) -> bool {
        matches!(c, Cell::Block("water"))
    }

    #[test]
    fn the_ridge_channel_joins_spring_pool_and_reservoir() {
        let (a, b) = (LAKES[SPRING].c, LAKES[RESERVOIR].c);
        let l = network()
            .lakes
            .iter()
            .find(|q| q.0 == "spring pool")
            .unwrap()
            .3;
        let steps = 400;
        let mut dry = Vec::new();
        for k in 0..=steps {
            let t = k as f64 / steps as f64;
            let p = ridge_point(a, b, t);
            let (x, z) = (p.0.round() as i32, p.1.round() as i32);
            let wet = |y: i32| matches!(cell(x, y, z), Cell::Block(n) if n == "water" || n.starts_with("flowing_water_"));
            // Spring pool and reservoir water sit at their own levels; in between it must be the channel's.
            if dist((x as f64, z as f64), b) > 8.0
                && dist((x as f64, z as f64), a) > 12.0
                && !(l - 8..=l).any(wet)
            {
                dry.push((x, z));
            }
        }
        assert!(
            dry.is_empty(),
            "channel breaks at {:?}",
            &dry[..dry.len().min(5)]
        );
    }

    /// The river through the ice ridge runs under the mountain: from the spring pool's shore to the valley bridge, and
    /// from the bridge to the reservoir, no water column sees the sky, headroom is about three blocks, and wherever the
    /// mountain stood over the tunnel its own top is still there (Nate, 21 Dec).
    #[test]
    fn the_ridge_river_never_sees_the_sky_inside_the_mountain() {
        let n = network();
        let (a, b) = (LAKES[SPRING].c, LAKES[RESERVOIR].c);
        let mut under = 0;
        let mut flips = 0;
        let mut was = None;
        for k in 0..=1200 {
            let p = ridge_point(a, b, k as f64 / 1200.0);
            let (x, z) = (p.0.floor() as i32, p.1.floor() as i32);
            let Some(c) = n.cols.get(&(x, z)) else {
                continue;
            };
            let Some(w) = c.water.filter(|_| c.span) else {
                continue; // a lake at either end
            };
            let covered = c.roof.is_some();
            if was != Some(covered) {
                flips += 1;
                was = Some(covered);
            }
            if c.old > w.surf + 5 {
                assert!(
                    covered,
                    "{x},{z}: {} blocks of mountain cut open",
                    c.old - w.surf
                );
            }
            for (dx, dz) in [(0, 0), (1, 0), (-1, 0), (0, 1), (0, -1)] {
                let (x, z) = (x + dx, z + dz);
                let Some(c) = n.cols.get(&(x, z)).filter(|c| c.span && c.roof.is_some()) else {
                    continue;
                };
                let w = c.water.unwrap();
                under += 1;
                let open = (w.surf + 1..=w.surf + 12)
                    .take_while(|&y| {
                        matches!(cell(x, y, z), Cell::Air)
                            || matches!(cell(x, y, z), Cell::Block(b) if b.starts_with("flowing"))
                    })
                    .count();
                assert!((2..=5).contains(&open), "{x},{z}: headroom {open}");
                // At the two lakes the cliff is laid back, so only the rock over the roof is checked there.
                let pool = dist((x as f64, z as f64), ridge_point(a, b, 0.09));
                let hill = dist((x as f64, z as f64), b);
                let own = c.old > c.roof.unwrap() + 3 && pool > 18.0 && hill > 34.0;
                let top = if own { c.old } else { c.roof.unwrap() + 1 };
                assert!(
                    !matches!(cell(x, top, z), Cell::Air),
                    "{x},{z}: no mountain over the river"
                );
                if own {
                    assert_eq!(
                        cell(x, c.old, z),
                        default_ground(x, z).unwrap().1,
                        "{x},{z}: not the mountain's own top"
                    );
                }
            }
        }
        assert!(under > 2000, "only {under} samples under the mountain");
        assert!(flips <= 3, "the tunnel is broken into {flips} stretches");
    }

    #[test]
    fn the_ridge_fall_is_fed_by_the_river_in_the_tunnel() {
        let n = network();
        let water = |x: i32, z: i32| n.cols.get(&(x, z)).and_then(|c| c.water).map(|w| w.surf);
        let (a, b) = (LAKES[SPRING].c, LAKES[RESERVOIR].c);
        // From the river in the tunnel, over water that never climbs, on the south side of the ridge.
        let mut todo: Vec<(i32, i32)> = (300..700)
            .map(|k| ridge_point(a, b, k as f64 / 1200.0))
            .map(|p| (p.0.floor() as i32, p.1.floor() as i32))
            .filter(|p| n.cols.get(p).is_some_and(|c| c.roof.is_some()))
            .collect();
        let start = todo.iter().filter_map(|p| water(p.0, p.1)).max().unwrap();
        let mut seen: BTreeSet<(i32, i32)> = todo.iter().copied().collect();
        let mut foot = 0;
        while let Some((x, z)) = todo.pop() {
            let here = water(x, z).unwrap();
            foot += usize::from(here <= start - 28);
            for q in [(x + 1, z), (x - 1, z), (x, z + 1), (x, z - 1)] {
                if q.0 < 40 && water(q.0, q.1).is_some_and(|w| w <= here) && seen.insert(q) {
                    todo.push(q);
                }
            }
        }
        assert!(
            foot > 60,
            "the river reaches {foot} columns of the pool under the fall"
        );
        // Every roofed column, the arm to the cave mouth included, has rock between its water and the sky.
        for (&(x, z), c) in n.cols.iter().filter(|(_, c)| c.roof.is_some()) {
            let r = c.roof.unwrap();
            assert!(
                (r + 1..=r + 3).any(|y| !matches!(cell(x, y, z), Cell::Air)),
                "{x},{z}: open sky over the river"
            );
        }
    }

    #[test]
    fn deterministic() {
        let a = Network::build(&default_ground);
        let b = Network::build(&default_ground);
        assert_eq!(a.cols.len(), b.cols.len());
        for (k, ca) in a.cols.iter().step_by(37) {
            for y in 50..110 {
                assert_eq!(a.overlay(k.0, y, k.1), b.overlay(k.0, y, k.1));
            }
            let _ = ca;
        }
    }

    #[test]
    fn every_lake_has_water_and_a_level_at_or_under_the_ground() {
        let n = network();
        assert_eq!(n.lakes.len(), 5);
        for &(name, cx, cz, surf) in &n.lakes {
            let mut found = false;
            // Within a few blocks of the centre (the reservoir carries a rock islet).
            for (dx, dz) in (-7..=7).flat_map(|x| (-7..=7).map(move |z| (x, z))) {
                for y in surf - 6..=surf {
                    if is_water(cell(cx + dx, y, cz + dz)) {
                        found = true;
                    }
                }
            }
            assert!(found, "{name} has no water at its centre");
        }
    }

    #[test]
    fn rivers_never_climb() {
        for lv in &network().river_levels {
            assert!(lv.windows(2).all(|w| w[1] <= w[0]), "a river rises");
            assert!(lv.first() > lv.last(), "a river is flat");
        }
    }

    #[test]
    fn aqueduct_has_a_steady_slope_and_ends_above_the_lake() {
        let (start, end, len) = network().aqueduct;
        assert!(len > 60, "aqueduct too short: {len}");
        assert!(start > end && start - end <= 30);
        let orchard = network().lakes[ORCHARD].3;
        assert!(end > orchard, "the spill must fall into the lake");
    }

    /// The real fluid rules (`terrane_core::fluid`) are run over everything the module generates: any cell that
    /// would change when an edit wakes the water is a leak, a floating cube, a cut-off fall or a source with no pool.
    #[test]
    fn generated_water_is_settled() {
        let u = unsettled();
        assert!(
            u.is_empty(),
            "{} cells would move; first {:?}",
            u.len(),
            &u[..u.len().min(6)]
        );
    }

    /// Slower: the same over every water cell on the island, the layout's ponds and ditches included.
    #[test]
    #[ignore = "about a minute; run with --ignored"]
    fn all_garden_water_is_settled() {
        let u = unsettled_island();
        assert!(
            u.is_empty(),
            "{} cells would move; first {:?}",
            u.len(),
            &u[..u.len().min(6)]
        );
    }

    /// Water cells (source or flowing) that hang: nothing solid or watery under them, other than the world floor.
    #[test]
    fn no_water_floats() {
        let n = network();
        let is_w = |c: Cell| matches!(c, Cell::Block(b) if b == "water" || b.starts_with("flowing_water_"));
        let keys: Vec<(i32, i32)> = n.cols.keys().chain(n.void.keys()).copied().collect();
        let mut bad = Vec::new();
        for (x, z) in keys {
            for y in 1..=garden_layout::TOP_Y {
                if is_w(cell(x, y, z)) && matches!(cell(x, y - 1, z), Cell::Air) {
                    bad.push((x, y, z));
                }
            }
        }
        assert!(
            bad.is_empty(),
            "{} floating water cells, first {:?}",
            bad.len(),
            &bad[..bad.len().min(6)]
        );
    }

    /// Every fall off the island goes all the way to the world floor, one column per water cell on the edge.
    #[test]
    fn falls_off_the_edge_reach_the_floor() {
        let n = network();
        assert!(n.tails.len() >= 5, "only {} tails", n.tails.len());
        for &(x, z, top) in &n.tails {
            assert!(
                garden_layout::column(x, z).is_none(),
                "tail {x},{z} is over ground"
            );
            for y in 0..top {
                assert_eq!(cell(x, y, z), flow(8), "tail {x},{z} breaks at {y}");
            }
            assert_eq!(cell(x, top, z), flow(7));
            assert_eq!(cell(x, top + 1, z), Cell::Air);
        }
    }

    /// A river that drops more than a block pours into the lower water as a settled fall (7 on top, 8 under).
    #[test]
    fn steps_in_a_river_are_falls() {
        let n = network();
        let falls: Vec<_> = n.cols.iter().filter(|(_, c)| c.fall.is_some()).collect();
        assert!(falls.len() > 20, "too few falls: {}", falls.len());
        for (&(x, z), c) in falls {
            let (w, top) = (c.water.unwrap(), c.fall.unwrap());
            assert!(top > w.surf);
            assert_eq!(cell(x, top, z), flow(7), "fall top at {x},{z}");
            for y in w.surf + 1..top {
                assert_eq!(cell(x, y, z), flow(8), "fall column at {x},{y},{z}");
            }
            assert!(
                is_water(cell(x, w.surf, z)),
                "no pool at the foot of the fall at {x},{z}"
            );
        }
    }

    /// Nothing is clipped into rock: no fall or channel cell sits where the layout keeps a solid block.
    #[test]
    fn falls_are_not_inside_rock() {
        let n = network();
        for (&(x, z), c) in n.cols.iter() {
            let Some(top) = c.fall else { continue };
            let w = c.water.unwrap();
            for y in w.surf + 1..=top {
                let here = cell(x, y, z);
                assert!(
                    matches!(here, Cell::Block(b) if b.starts_with("flowing_water_")),
                    "{x},{y},{z} is {here:?}"
                );
            }
        }
    }

    #[test]
    fn nothing_near_the_spawn_and_all_inside_the_border() {
        let [sx, _, sz] = garden_layout::SPAWN;
        for z in sz - 20..=sz + 4 {
            for x in sx - 20..=sx + 20 {
                assert!(
                    footprint(x, z).is_none(),
                    "water touches the arrival at {x},{z}"
                );
            }
        }
        for &(x, z) in network().cols.keys() {
            assert!(x.abs() <= garden_layout::BORDER_HALF && z.abs() <= garden_layout::BORDER_HALF);
        }
    }

    #[test]
    fn footbridges_and_docks_exist() {
        let n = network();
        let planks = n
            .cols
            .values()
            .filter(|c| c.stamps.iter().any(|s| s.2 == Cell::Block("plank")))
            .count();
        assert!(planks > 60, "too few plank cells: {planks}");
        let arches = n
            .cols
            .values()
            .filter(|c| c.stamps.iter().any(|s| s.2 == Cell::Block("stone_brick")))
            .count();
        assert!(arches > 200, "aqueduct missing: {arches}");
    }

    #[test]
    fn every_rim_fall_has_a_feeder_stream_that_reaches_it() {
        let n = network();
        assert_eq!(
            n.stream_ends.len(),
            garden_layout::underside::FALL_DIRS.len()
        );
        for &(fx, fz, x, z, _) in &n.stream_ends {
            // the stream ends past the island's edge; water must leave the island within a few blocks of that point
            let near = n
                .tails
                .iter()
                .any(|&(tx, tz, _)| (tx - x).abs() <= 8 && (tz - z).abs() <= 8);
            assert!(
                near,
                "the stream for fall {fx},{fz} never leaves the island near {x},{z}"
            );
        }
    }

    #[test]
    fn every_cell_it_places_is_a_registry_block() {
        let n = network();
        let mut names: Vec<Cell> = Vec::new();
        for c in n.cols.values() {
            for s in &c.stamps {
                names.push(s.2);
            }
            if let Some(l) = c.land {
                names.push(l.surface);
                names.push(l.above);
            }
        }
        let has = |b: &str| crate::blocks::REGISTRY.id_of(b).is_some();
        for c in names {
            if let Some(nm) = c.name(&has) {
                assert!(has(nm), "unknown block {nm}");
            }
        }
    }
}
