//! The world plan: a tiny description of the whole world, computed once from the seed
//! before any chunk exists. Chunks consult it, so they can be built in any order and still agree.
use crate::{
    content::{SpawnContent, NO_SPAWN},
    noise::*,
    salt,
    terrain::{
        base_height, climate_biome, coarse_height, is_spawn_biome, spawn_biome_pick,
        spawn_biome_rank, Biome,
    },
    SEA,
};
use std::{
    cmp::Reverse,
    collections::{BinaryHeap, HashMap},
};

/// Side of a routing cell, in blocks. Trails are searched on this grid, so a route bends around a bay in steps of this size.
const ROUTE_CELL: f32 = 16.0;
/// How far past the two ends a trail search may look, in blocks. Enough to go round a bay or an island.
const ROUTE_MARGIN: f32 = 320.0;
/// Steepest grade a trail may take, in blocks of height per block of distance. Steeper steps are not allowed.
const ROUTE_MAX_GRADE: f32 = 1.5;
/// Extra cost per unit of grade on a step, so trails wind round hills and switchback up slopes.
const ROUTE_GRADE_COST: f32 = 6.0;
/// Extra cost per unit of grade past `ROUTE_MAX_GRADE`. Only the fallback route takes such steps.
const ROUTE_STEEP_COST: f32 = 30.0;
/// Widest a switchback may swing sideways, in blocks, to keep its legs under the grade cap.
const ROUTE_SWITCHBACK_WIDTH: f32 = 40.0;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind {
    SpawnPlaza,
    WatchTower,
    GreatArch,
    ElderTree,
    StoneRing,
    Ziggurat,
    Lighthouse,
    Obelisk,
}
/// The seven landmarks beyond spawn. Each appears exactly once per world.
pub const UNIQUE: [Kind; 7] = [
    Kind::StoneRing,
    Kind::ElderTree,
    Kind::WatchTower,
    Kind::GreatArch,
    Kind::Lighthouse,
    Kind::Ziggurat,
    Kind::Obelisk,
];

#[derive(Clone, Debug)]
pub struct Landmark {
    pub kind: Kind,
    pub x: i32,
    pub z: i32,
    /** ground is flattened inside this radius */
    pub radius: f32,
    /** height the ground is pulled to */
    pub ground: f32,
}
pub struct WorldPlan {
    pub seed: u64,
    /// The spawn plaza's content (see `content`). `new` leaves it empty; `with_spawn` sets the game's.
    pub spawn: &'static dyn SpawnContent,
    /// The biome of the spawn village (`spawn_choice`), read once so a column does not search for it.
    pub spawn_biome: Biome,
    pub landmarks: Vec<Landmark>,
    /** pairs of landmark indices joined by a trail */
    pub routes: Vec<(usize, usize)>,
    /** The polyline each route follows, in blocks, parallel to `routes`. It runs over land only, bending round water.
     *  Empty when no land route joins the two landmarks, and then the route has no trail. */
    pub trails: Vec<Vec<(f32, f32)>>,
    /// Per route: true when no route fits the grade cap, so the trail is a steep fallback (`ROUTE_STEEP_COST`).
    pub steep: Vec<bool>,
    /// Trail segments by `TRAIL_BUCKET`-block square, so a point only checks the segments near it.
    trail_index: TrailIndex,
}
/// Side of a trail index square, in blocks. Larger than the longest distance a caller asks about (12 + the wander).
const TRAIL_BUCKET: f32 = 64.0;

/// Trail segments in a dense grid of `TRAIL_BUCKET` squares covering every trail. A lookup is an index, not a hash,
/// because the terrain asks for every column.
#[derive(Clone, Default)]
struct TrailIndex {
    origin: (i32, i32),
    size: (i32, i32),
    cells: Vec<Vec<TrailSeg>>,
    /// One flag per `MASK_CELL` square: true when a trail is within `MASK_REACH` of the square's centre. A column in a
    /// square with no flag cannot be near a trail, so the terrain skips the segment search for it.
    mask: Vec<bool>,
    mask_origin: (i32, i32),
    mask_size: (i32, i32),
}

/// Blocks past the nearest trail leg over which its height is blended with the next leg's (see `trail_ground`).
const SOFT_BAND: f32 = 6.0;
/// How far `trail_distance` searches, in blocks. The terrain only compares its answer with values under 12, so 16 is enough.
const TRAIL_QUERY: f32 = 16.0;
/// Side of a near-trail mask square, in blocks.
const MASK_CELL: f32 = 16.0;
/// A square is flagged when a trail comes within this many blocks of its centre. Larger than the terrain's reach
/// (12 plus the wander, 56) and the half diagonal of a square, so a flag never misses a column that is near a trail.
const MASK_REACH: f32 = 40.0;

/// Blocks either side of a trail sample over which the terrain is averaged to make the trail's profile.
const PROFILE_HALF: usize = 6;
/// Steepest climb a trail's profile may take, in blocks of height per block along the trail. 0.4 is a gentle
/// staircase (a block of rise every 2.5 blocks); a trail climbs by a slab at each half block and by a full step where
/// this allows, never up a wall. It was 0.25, which cut about half of the mountain trail once the profile followed
/// the carved ground. 0.45 and up break the one-block adjacency rule (`tests/trail_profile.rs`).
const PROFILE_GRADE: f32 = 0.4;
/// How far the raw ground may sit from the profile before the trail is cut there. A bigger gap is a cliff or a bluff.
const CUT_DEVIATION: f32 = 2.5;
/// A run of walkable trail shorter than this many blocks is dropped, so a trail never stubs out on a slope.
const MIN_RUN: usize = 10;
/// Two walkable points closer than this (blocks) are a clash when their profiles differ by more than `CLASH_HEIGHT`.
const CLASH_REACH: f32 = 6.0;
/// Profile height gap (blocks) between two close trail points that counts as a clash.
const CLASH_HEIGHT: f32 = 1.0;
/// Blocks of trail per index segment. Longer segments mean fewer segments to test for each column.
const SEG_BLOCKS: usize = 4;
/// Points this close along the same trail (in samples, one block each) are one stretch, not a clash.
const CLASH_ARC: usize = 4;
/// Two points on one trail fold back when they sit closer than this share of their distance along the route.
const FOLD_RATIO: f32 = 0.6;

/// One trail sampled every block: the points, the profile height at each, and which points are walkable.
struct TrailProfile {
    pts: Vec<(f32, f32)>,
    p: Vec<f32>,
    walk: Vec<bool>,
}

/// One block of a trail's centre line, with the height its ground is pulled to at each end (the profile).
#[derive(Clone, Copy, Debug)]
struct TrailSeg {
    a: (f32, f32),
    b: (f32, f32),
    ha: f32,
    hb: f32,
}

/// Distance from (x, z) to a trail segment, and the profile height at the nearest point on it.
fn seg_hit(x: f32, z: f32, s: &TrailSeg) -> (f32, f32) {
    let (dx, dz) = (s.b.0 - s.a.0, s.b.1 - s.a.1);
    let len2 = dx * dx + dz * dz;
    let t = if len2 > 0.0 {
        (((x - s.a.0) * dx + (z - s.a.1) * dz) / len2).clamp(0.0, 1.0)
    } else {
        0.0
    };
    let d = ((x - s.a.0 - dx * t).powi(2) + (z - s.a.1 - dz * t).powi(2)).sqrt();
    (d, s.ha + (s.hb - s.ha) * t)
}

/// The points of a polyline every `step` blocks, the last point included.
fn resample(line: &[(f32, f32)], step: f32) -> Vec<(f32, f32)> {
    let mut out = Vec::new();
    for w in line.windows(2) {
        let (a, b) = (w[0], w[1]);
        let len = ((b.0 - a.0).powi(2) + (b.1 - a.1).powi(2)).sqrt();
        let n = (len / step).ceil().max(1.0) as usize;
        for k in 0..n {
            let t = k as f32 / n as f32;
            out.push((a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * t));
        }
    }
    if let Some(&last) = line.last() {
        out.push(last);
    }
    out
}

/// How far the old trail wander moves a point (blocks): the route is laid out in a warped space, and `unwarp` puts
/// it where the ground really is. Each axis moves at most 30.
fn warp(seed: u64, x: f32, z: f32) -> (f32, f32) {
    (
        (fbm(seed ^ salt::TRAIL_WARP_X, x * 0.01, z * 0.01, 2) - 0.5) * 60.0,
        (fbm(seed ^ salt::TRAIL_WARP_Z, x * 0.01, z * 0.01, 2) - 0.5) * 60.0,
    )
}

/// The world point whose warped position is `q`: where a route point really is. The warp is smooth, so the fixed
/// point `u = q - warp(u)` converges in a few passes. Baking it in here means the profile is measured on the ground
/// the path actually crosses, not on ground up to 42 blocks away.
fn unwarp(seed: u64, q: (f32, f32)) -> (f32, f32) {
    let mut u = q;
    for _ in 0..6 {
        let d = warp(seed, u.0, u.1);
        u = (q.0 - d.0, q.1 - d.1);
    }
    u
}

/// The walkable pieces of one trail, each a one-block segment carrying its profile height at both ends.
///
/// The profile is the terrain averaged over `PROFILE_HALF` blocks either side, then limited to `PROFILE_GRADE` per
/// block, so it climbs and falls smoothly. Where the raw ground sits too far from the profile, or under the sea, the
/// trail is cut. Runs shorter than `MIN_RUN` are dropped. Depends only on the seed and the route.
fn trail_profile(ground: &dyn Fn(f32, f32) -> f32, line: &[(f32, f32)]) -> TrailProfile {
    let pts = resample(line, 1.0);
    let n = pts.len();
    if n < 2 {
        return TrailProfile {
            pts,
            p: Vec::new(),
            walk: Vec::new(),
        };
    }
    let raw: Vec<f32> = pts.iter().map(|p| ground(p.0, p.1)).collect();
    let mut p: Vec<f32> = (0..n)
        .map(|i| {
            let lo = i.saturating_sub(PROFILE_HALF);
            let hi = (i + PROFILE_HALF).min(n - 1);
            raw[lo..=hi].iter().sum::<f32>() / (hi - lo + 1) as f32
        })
        .collect();
    // Limit the climb both ways. After the backward pass every neighbouring pair is within the grade.
    for i in 1..n {
        p[i] = p[i].clamp(p[i - 1] - PROFILE_GRADE, p[i - 1] + PROFILE_GRADE);
    }
    for i in (0..n - 1).rev() {
        p[i] = p[i].clamp(p[i + 1] - PROFILE_GRADE, p[i + 1] + PROFILE_GRADE);
    }
    let walk: Vec<bool> = (0..n)
        .map(|i| p[i] > SEA as f32 + 1.0 && (raw[i] - p[i]).abs() <= CUT_DEVIATION)
        .collect();
    TrailProfile { pts, p, walk }
}

/// Cuts every trail where two walkable stretches come within `CLASH_REACH` of each other at heights more than
/// `CLASH_HEIGHT` apart (a switchback's legs). Only one profile can be under a column, so neither leg is walkable
/// there. Then keeps the runs of at least `MIN_RUN` points and returns their segments, one list per trail.
fn trail_segments(profiles: &[TrailProfile]) -> Vec<Vec<TrailSeg>> {
    let mut walk: Vec<Vec<bool>> = profiles.iter().map(|t| t.walk.clone()).collect();
    let cell = |p: (f32, f32)| {
        (
            (p.0 / CLASH_REACH).floor() as i32,
            (p.1 / CLASH_REACH).floor() as i32,
        )
    };
    let mut grid: HashMap<(i32, i32), Vec<(usize, usize)>> = HashMap::new();
    for (t, pr) in profiles.iter().enumerate() {
        for (i, &w) in pr.walk.iter().enumerate() {
            if w {
                grid.entry(cell(pr.pts[i])).or_default().push((t, i));
            }
        }
    }
    for (t, pr) in profiles.iter().enumerate() {
        for i in 0..pr.walk.len() {
            if !pr.walk[i] {
                continue;
            }
            let (cx, cz) = cell(pr.pts[i]);
            let mut clash = false;
            'near: for dx in -1..=1 {
                for dz in -1..=1 {
                    let Some(list) = grid.get(&(cx + dx, cz + dz)) else {
                        continue;
                    };
                    for &(t2, j) in list {
                        // Along the same trail, only a fold clashes: two points close in the plane but far along
                        // the route. A point a few blocks along a bend is the same stretch, however steep.
                        let arc = i.abs_diff(j);
                        let q = profiles[t2].pts[j];
                        let (ax, az) = (pr.pts[i].0 - q.0, pr.pts[i].1 - q.1);
                        let gap = (ax * ax + az * az).sqrt();
                        if t2 == t && (arc <= CLASH_ARC || gap >= FOLD_RATIO * arc as f32) {
                            continue;
                        }
                        if gap <= CLASH_REACH && (pr.p[i] - profiles[t2].p[j]).abs() > CLASH_HEIGHT
                        {
                            clash = true;
                            break 'near;
                        }
                    }
                }
            }
            if clash {
                walk[t][i] = false;
            }
        }
    }
    profiles
        .iter()
        .zip(walk.iter())
        .map(|(pr, w)| {
            let mut out = Vec::new();
            let n = w.len();
            let mut i = 0;
            while i < n {
                if !w[i] {
                    i += 1;
                    continue;
                }
                let start = i;
                while i < n && w[i] {
                    i += 1;
                }
                // Points start..i are walkable; the segments between them are start..i-1.
                if i - start >= MIN_RUN {
                    // One segment per `SEG_BLOCKS` samples: fewer segments to test per column, and the profile is
                    // linear between them.
                    let mut k = start;
                    while k < i - 1 {
                        let e = (k + SEG_BLOCKS).min(i - 1);
                        out.push(TrailSeg {
                            a: pr.pts[k],
                            b: pr.pts[e],
                            ha: pr.p[k],
                            hb: pr.p[e],
                        });
                        k = e;
                    }
                }
            }
            out
        })
        .collect()
}

impl TrailIndex {
    fn new(trails: &[Vec<(f32, f32)>], segs: &[Vec<TrailSeg>]) -> Self {
        let mut lo = (i32::MAX, i32::MAX);
        let mut hi = (i32::MIN, i32::MIN);
        for line in trails {
            for p in line {
                lo = (
                    lo.0.min((p.0 / TRAIL_BUCKET).floor() as i32),
                    lo.1.min((p.1 / TRAIL_BUCKET).floor() as i32),
                );
                hi = (
                    hi.0.max((p.0 / TRAIL_BUCKET).floor() as i32),
                    hi.1.max((p.1 / TRAIL_BUCKET).floor() as i32),
                );
            }
        }
        if lo.0 > hi.0 {
            return Self::default();
        }
        let size = (hi.0 - lo.0 + 1, hi.1 - lo.1 + 1);
        let mut cells = vec![Vec::new(); (size.0 * size.1) as usize];
        for seg in segs.iter().flatten() {
            let i0 = (seg.a.0.min(seg.b.0) / TRAIL_BUCKET).floor() as i32 - lo.0;
            let i1 = (seg.a.0.max(seg.b.0) / TRAIL_BUCKET).floor() as i32 - lo.0;
            let j0 = (seg.a.1.min(seg.b.1) / TRAIL_BUCKET).floor() as i32 - lo.1;
            let j1 = (seg.a.1.max(seg.b.1) / TRAIL_BUCKET).floor() as i32 - lo.1;
            for i in i0..=i1 {
                for j in j0..=j1 {
                    cells[(j * size.0 + i) as usize].push(*seg);
                }
            }
        }
        let mut index = Self {
            origin: lo,
            size,
            cells,
            ..Self::default()
        };
        index.build_mask(trails);
        index
    }
    fn build_mask(&mut self, trails: &[Vec<(f32, f32)>]) {
        let mut lo = (f32::MAX, f32::MAX);
        let mut hi = (f32::MIN, f32::MIN);
        for line in trails {
            for p in line {
                lo = (lo.0.min(p.0), lo.1.min(p.1));
                hi = (hi.0.max(p.0), hi.1.max(p.1));
            }
        }
        if lo.0 > hi.0 {
            return;
        }
        let origin = (
            ((lo.0 - MASK_REACH) / MASK_CELL).floor() as i32,
            ((lo.1 - MASK_REACH) / MASK_CELL).floor() as i32,
        );
        let size = (
            ((hi.0 + MASK_REACH) / MASK_CELL).ceil() as i32 - origin.0 + 1,
            ((hi.1 + MASK_REACH) / MASK_CELL).ceil() as i32 - origin.1 + 1,
        );
        let mut mask = vec![false; (size.0 * size.1) as usize];
        for line in trails {
            for w in line.windows(2) {
                let (a, b) = (w[0], w[1]);
                let i0 = ((a.0.min(b.0) - MASK_REACH) / MASK_CELL).floor() as i32 - origin.0;
                let i1 = ((a.0.max(b.0) + MASK_REACH) / MASK_CELL).ceil() as i32 - origin.0;
                let j0 = ((a.1.min(b.1) - MASK_REACH) / MASK_CELL).floor() as i32 - origin.1;
                let j1 = ((a.1.max(b.1) + MASK_REACH) / MASK_CELL).ceil() as i32 - origin.1;
                for j in j0.max(0)..=j1.min(size.1 - 1) {
                    for i in i0.max(0)..=i1.min(size.0 - 1) {
                        let c = (
                            (origin.0 + i) as f32 * MASK_CELL + MASK_CELL * 0.5,
                            (origin.1 + j) as f32 * MASK_CELL + MASK_CELL * 0.5,
                        );
                        if segment_distance(c.0, c.1, a, b) <= MASK_REACH {
                            mask[(j * size.0 + i) as usize] = true;
                        }
                    }
                }
            }
        }
        self.mask = mask;
        self.mask_origin = origin;
        self.mask_size = size;
    }
    /// False when the square holding (x, z) is too far from every trail for `trail_distance_within` to find one.
    fn may_be_near(&self, x: f32, z: f32) -> bool {
        let i = (x / MASK_CELL).floor() as i32 - self.mask_origin.0;
        let j = (z / MASK_CELL).floor() as i32 - self.mask_origin.1;
        if i < 0 || j < 0 || i >= self.mask_size.0 || j >= self.mask_size.1 {
            return false;
        }
        self.mask[(j * self.mask_size.0 + i) as usize]
    }
    /// Segments in the squares a circle of `radius` around (x, z) touches. Empty outside the trails' bounds.
    fn near(&self, x: f32, z: f32, radius: f32) -> impl Iterator<Item = &TrailSeg> + '_ {
        let i0 = ((x - radius) / TRAIL_BUCKET).floor() as i32 - self.origin.0;
        let i1 = ((x + radius) / TRAIL_BUCKET).floor() as i32 - self.origin.0;
        let j0 = ((z - radius) / TRAIL_BUCKET).floor() as i32 - self.origin.1;
        let j1 = ((z + radius) / TRAIL_BUCKET).floor() as i32 - self.origin.1;
        let (i0, i1) = (i0.max(0), i1.min(self.size.0 - 1));
        let (j0, j1) = (j0.max(0), j1.min(self.size.1 - 1));
        (j0..=j1)
            .flat_map(move |j| (i0..=i1).map(move |i| (j * self.size.0 + i) as usize))
            .filter_map(move |c| self.cells.get(c))
            .flatten()
    }
}

/// Chaikin corner cutting: each pass replaces every corner with two points a quarter and three quarters along its
/// legs. The first and last points stay where they are, so a trail still starts and ends at its landmarks.
fn chaikin(line: &[(f32, f32)], passes: u32) -> Vec<(f32, f32)> {
    let mut pts = line.to_vec();
    for _ in 0..passes {
        if pts.len() < 3 {
            break;
        }
        let mut next = Vec::with_capacity(pts.len() * 2);
        next.push(pts[0]);
        for w in pts.windows(2) {
            let (a, b) = (w[0], w[1]);
            next.push((0.75 * a.0 + 0.25 * b.0, 0.75 * a.1 + 0.25 * b.1));
            next.push((0.25 * a.0 + 0.75 * b.0, 0.25 * a.1 + 0.75 * b.1));
        }
        next.push(*pts.last().unwrap());
        pts = next;
    }
    pts
}

/// Cuts each steep step of a fallback route into switchbacks: legs that zig-zag across the slope, so each one is
/// under the grade cap. A step is only cut when every turn of the zig-zag is land, and only when the lateral room
/// needed is at most `ROUTE_SWITCHBACK_WIDTH`; otherwise the step is kept as it was.
fn carve_switchbacks(seed: u64, line: &[(f32, f32)]) -> Vec<(f32, f32)> {
    let mut out = Vec::with_capacity(line.len());
    if let Some(&first) = line.first() {
        out.push(first);
    }
    for w in line.windows(2) {
        let (p0, p1) = (w[0], w[1]);
        let (h0, h1) = (
            coarse_height(seed, p0.0, p0.1),
            coarse_height(seed, p1.0, p1.1),
        );
        let d = ((p1.0 - p0.0).powi(2) + (p1.1 - p0.1).powi(2)).sqrt();
        let dh = (h1 - h0).abs();
        if d <= 0.0 || dh / d <= ROUTE_MAX_GRADE {
            out.push(p1);
            continue;
        }
        // Legs needed so each leg's grade is under the cap, with some margin: n legs of run d / n, each climbing dh / n.
        let target = ROUTE_MAX_GRADE * 0.8;
        let mut carved = None;
        for n in 2..=24 {
            let run = d / n as f32;
            let rise = dh / n as f32;
            let need = rise / target;
            let half = if need * need > run * run {
                ((need * need - run * run).sqrt()) / 2.0
            } else {
                0.0
            };
            if half > ROUTE_SWITCHBACK_WIDTH {
                continue;
            }
            let (dx, dz) = ((p1.0 - p0.0) / d, (p1.1 - p0.1) / d);
            let (nx, nz) = (-dz, dx);
            let mut pts = Vec::with_capacity(2 * n);
            let mut ok = true;
            for k in 1..n {
                let t = k as f32 / n as f32;
                let base = (p0.0 + (p1.0 - p0.0) * t, p0.1 + (p1.1 - p0.1) * t);
                let side = if k % 2 == 1 { half } else { -half };
                let turn = (base.0 + nx * side, base.1 + nz * side);
                if coarse_height(seed, turn.0, turn.1) < SEA as f32 {
                    ok = false;
                    break;
                }
                pts.push(turn);
            }
            if ok {
                carved = Some(pts);
                break;
            }
        }
        if let Some(pts) = carved {
            out.extend(pts);
        }
        out.push(p1);
    }
    out
}

/// The land route between two landmarks, as a polyline from one to the other. A* over a grid of `ROUTE_CELL`
/// blocks, where a cell is passable when it is land (or inside a landmark's footprint, which is raised to land).
/// Deterministic: the grid, the costs and the heap order depend only on the seed and the landmarks. Returns no points
/// when the two cannot be joined by land inside the search box.
fn route_on_land(
    seed: u64,
    landmarks: &[Landmark],
    a: usize,
    b: usize,
    max_grade: f32,
) -> Vec<(f32, f32)> {
    let (pa, pb) = (&landmarks[a], &landmarks[b]);
    let (ax, az, bx, bz) = (pa.x as f32, pa.z as f32, pb.x as f32, pb.z as f32);
    let x0 = ax.min(bx) - ROUTE_MARGIN;
    let z0 = az.min(bz) - ROUTE_MARGIN;
    let nx = ((ax.max(bx) + ROUTE_MARGIN - x0) / ROUTE_CELL).ceil() as i32 + 1;
    let nz = ((az.max(bz) + ROUTE_MARGIN - z0) / ROUTE_CELL).ceil() as i32 + 1;
    let cell_xz = |i: i32, j: i32| (x0 + i as f32 * ROUTE_CELL, z0 + j as f32 * ROUTE_CELL);
    // Ground height per cell, computed once. A cell is land when it is above the sea or inside a landmark's footprint.
    let mut ground = vec![f32::NAN; (nx * nz) as usize];
    let mut height = |i: i32, j: i32| -> f32 {
        let k = (j * nx + i) as usize;
        if ground[k].is_nan() {
            let (x, z) = cell_xz(i, j);
            let on_landmark = landmarks
                .iter()
                .any(|lm| lm.rim_distance(x, z) < lm.radius * 1.6);
            ground[k] = if on_landmark {
                SEA as f32 + 2.0
            } else {
                coarse_height(seed, x, z)
            };
        }
        ground[k]
    };
    let idx = |i: i32, j: i32| (j * nx + i) as usize;
    let start = (
        ((ax - x0) / ROUTE_CELL).round() as i32,
        ((az - z0) / ROUTE_CELL).round() as i32,
    );
    let goal = (
        ((bx - x0) / ROUTE_CELL).round() as i32,
        ((bz - z0) / ROUTE_CELL).round() as i32,
    );
    let heuristic = |i: i32, j: i32| {
        let (dx, dz) = ((i - goal.0) as f32, (j - goal.1) as f32);
        (dx * dx + dz * dz).sqrt()
    };
    let cells = (nx * nz) as usize;
    // Whether the middle of each step is land, on a half-cell grid: 0 not yet known, 1 land, 2 water.
    let mut mid_dry = vec![0u8; (4 * nx * nz) as usize];
    let mut best = vec![f32::MAX; cells];
    let mut came = vec![u32::MAX; cells];
    let mut open = BinaryHeap::new();
    best[idx(start.0, start.1)] = 0.0;
    open.push(Reverse((0u64, idx(start.0, start.1) as u32)));
    let mut found = false;
    while let Some(Reverse((_, at))) = open.pop() {
        let (i, j) = (at as i32 % nx, at as i32 / nx);
        if (i, j) == goal {
            found = true;
            break;
        }
        let g = best[at as usize];
        for (di, dj) in [
            (1, 0),
            (-1, 0),
            (0, 1),
            (0, -1),
            (1, 1),
            (1, -1),
            (-1, 1),
            (-1, -1),
        ] {
            let (ni, nj) = (i + di, j + dj);
            if ni < 0 || nj < 0 || ni >= nx || nj >= nz {
                continue;
            }
            let hn = height(ni, nj);
            if hn < SEA as f32 {
                continue;
            }
            // The step's middle must be land too, so a trail never cuts across a narrow inlet or pond between two
            // dry cells.
            let mk = ((2 * j + dj) * (2 * nx) + 2 * i + di) as usize;
            if mid_dry[mk] == 0 {
                let (mx, mz) = cell_xz(i, j);
                let (mx, mz) = (
                    mx + di as f32 * ROUTE_CELL * 0.5,
                    mz + dj as f32 * ROUTE_CELL * 0.5,
                );
                // The quarter points too: a shore can bend into the step between its ends and its middle.
                let dry = |x: f32, z: f32| {
                    coarse_height(seed, x, z) >= SEA as f32
                        || landmarks
                            .iter()
                            .any(|lm| lm.rim_distance(x, z) < lm.radius * 1.6)
                };
                let (ex, ez) = (di as f32 * ROUTE_CELL * 0.25, dj as f32 * ROUTE_CELL * 0.25);
                let all_dry = dry(mx, mz) && dry(mx - ex, mz - ez) && dry(mx + ex, mz + ez);
                mid_dry[mk] = if all_dry { 1 } else { 2 };
            }
            if mid_dry[mk] == 2 {
                continue;
            }
            let step = if di != 0 && dj != 0 {
                std::f32::consts::SQRT_2
            } else {
                1.0
            };
            // Grade: the height change per block over this step. Too steep is not walkable, so it is not allowed.
            // Otherwise a steeper step costs more, so a climb winds across the slope instead of going straight up.
            let hc = height(i, j);
            let len = step * ROUTE_CELL;
            let grade = (hn - hc).abs() / len;
            if grade > max_grade {
                continue;
            }
            // Keep off the shore: near the sea the trail levelling would cut into the beach, so a low cell costs more.
            let low = if hn < SEA as f32 + 4.0 { 3.0 } else { 0.0 };
            // Past the normal cap a step is only a fallback: it costs much more, so the search takes it only when
            // no gentler route exists.
            let over = (grade - ROUTE_MAX_GRADE).max(0.0);
            let climb = 1.0 + ROUTE_GRADE_COST * grade + ROUTE_STEEP_COST * over;
            let ng = g + step * climb + low;
            let n = idx(ni, nj);
            if ng < best[n] {
                best[n] = ng;
                came[n] = at;
                let f = ng + heuristic(ni, nj);
                open.push(Reverse(((f * 1024.0) as u64, n as u32)));
            }
        }
    }
    if !found {
        return Vec::new();
    }
    // Walk back from the goal, then put the exact landmark centres at the two ends.
    let mut cells_on_route = vec![idx(goal.0, goal.1) as u32];
    while *cells_on_route.last().unwrap() as usize != idx(start.0, start.1) {
        cells_on_route.push(came[*cells_on_route.last().unwrap() as usize]);
    }
    let mut line: Vec<(f32, f32)> = cells_on_route
        .iter()
        .rev()
        .map(|&c| {
            let (i, j) = (c as i32 % nx, c as i32 / nx);
            cell_xz(i, j)
        })
        .collect();
    line[0] = (ax, az);
    *line.last_mut().unwrap() = (bx, bz);
    line
}

/// Distance from (x, z) to the segment from `a` to `b`.
fn segment_distance(x: f32, z: f32, a: (f32, f32), b: (f32, f32)) -> f32 {
    let (dx, dz) = (b.0 - a.0, b.1 - a.1);
    let len2 = dx * dx + dz * dz;
    let t = if len2 > 0.0 {
        (((x - a.0) * dx + (z - a.1) * dz) / len2).clamp(0.0, 1.0)
    } else {
        0.0
    };
    ((x - a.0 - dx * t).powi(2) + (z - a.1 - dz * t).powi(2)).sqrt()
}

impl Kind {
    pub fn radius(self) -> f32 {
        match self {
            Kind::SpawnPlaza => 40.0,
            Kind::Ziggurat => 44.0,
            Kind::ElderTree => 30.0,
            Kind::StoneRing => 30.0,
            _ => 22.0,
        }
    }
    /// Distance, in multiples of the radius, where the ground stops bending toward the landmark's height.
    /// Inside 1.0 the ground is flat; the spawn plaza eases out over a long ramp so its edge never cliffs.
    pub fn blend_outer(self) -> f32 {
        match self {
            Kind::SpawnPlaza => 3.5,
            _ => 2.4,
        }
    }
    /// Distance, in multiples of the radius, inside which the ground is exactly the landmark's height.
    /// The spawn plaza's flat pad reaches past its disc, so the paving never sits on the ramp.
    pub fn blend_flat(self) -> f32 {
        match self {
            Kind::SpawnPlaza => 1.4,
            _ => 1.0,
        }
    }
    /// Trees are never planted closer than this to the landmark's centre.
    pub fn clear_radius(self) -> f32 {
        match self {
            // Trees start 52 rim-blocks out (about 44 real blocks at the widest wander), just past the village's farthest
            // field, so a trunk never grows into a village block.
            Kind::SpawnPlaza => 52.0,
            _ => self.radius() * 1.15,
        }
    }
    /// How well a candidate site suits this landmark. Higher is better.
    fn score(self, ground: f32) -> f32 {
        let above = ground - SEA as f32;
        match self {
            Kind::Lighthouse => -(above - 3.0).abs(), // wants the shoreline
            Kind::WatchTower | Kind::Obelisk => above.min(120.0), // wants high ground
            _ => -(above - 14.0).abs(),               // wants gentle lowland
        }
    }
}
impl Landmark {
    /// Distance from the centre in blocks, as this landmark's rim sees it. The spawn plaza's rim is not a
    /// circle: its distance is divided by a slow wave in the angle, so the flat pad, the tree clearing and
    /// the treeline all wander by up to 18% (about 10 blocks at the pad). The wave's phases are fixed, so the
    /// shape is the same for every seed and every chunk. Other landmarks are round.
    pub fn rim_distance(&self, x: f32, z: f32) -> f32 {
        let (dx, dz) = (x - self.x as f32, z - self.z as f32);
        let d = (dx * dx + dz * dz).sqrt();
        if self.kind != Kind::SpawnPlaza {
            return d;
        }
        let a = dz.atan2(dx);
        // Four waves: three slow lobes, and two faster ones so the rim is never one smooth arc.
        let wave = 0.45 * (3.0 * a + 1.3).sin()
            + 0.3 * (5.0 * a + 4.1).sin()
            + 0.2 * (7.0 * a + 2.2).sin()
            + 0.12 * (11.0 * a + 0.7).sin()
            + 0.08 * (17.0 * a + 5.3).sin();
        d / (1.0 + 0.16 * wave)
    }
    /// Whether a tree candidate at (x, z) may be planted. `roll` is a hash in [0, 1) for this candidate.
    /// The spawn plaza thins its forest edge over 22 blocks past its clearing, so the treeline is not a wall.
    pub fn tree_allowed(&self, x: i32, z: i32, roll: f32) -> bool {
        let d = self.rim_distance(x as f32, z as f32);
        let clear = self.kind.clear_radius();
        if d <= clear {
            return false;
        }
        if self.kind == Kind::SpawnPlaza {
            return roll < smoothstep(clear, clear + 22.0, d);
        }
        true
    }
}
/// Blocks from the centre of a spawn candidate to the edge of the disc that must be mainland.
const MAINLAND_RADIUS: f32 = 96.0;
/// Spacing of the sample points inside that disc.
const MAINLAND_STEP: f32 = 16.0;
/// The share of the disc that must be dry ground for a site the search picks (above sea level).
const MAINLAND_SHARE: f32 = 0.75;
/// The share the origin needs to keep the spawn where it is. Lower than `MAINLAND_SHARE`, so a coastal origin (seed 1,
/// about 58% land) keeps its spawn and its world, and only the origin in the sea moves.
const ORIGIN_SHARE: f32 = 0.5;
/// How far above sea level a searched spawn site's ground must stand, so the plaza needs no lift.
const SPAWN_MIN_HEIGHT: f32 = 4.0;
/// How far from the origin the spawn may move, in blocks.
const SPAWN_SEARCH_MAX: i32 = 1600;
/// Spacing between the rings of spawn candidates searched outward from the origin.
const SPAWN_SEARCH_STEP: i32 = 32;

/// The share of sample points in a disc of `MAINLAND_RADIUS` round (x, z) that are dry land. A small islet scores near 0.
/// A pure function of the seed and the position.
fn land_share(seed: u64, x: i32, z: i32) -> f32 {
    let (mut land, mut total) = (0u32, 0u32);
    let n = (MAINLAND_RADIUS / MAINLAND_STEP).ceil() as i32;
    for j in -n..=n {
        for i in -n..=n {
            let (dx, dz) = (i as f32 * MAINLAND_STEP, j as f32 * MAINLAND_STEP);
            if dx * dx + dz * dz > MAINLAND_RADIUS * MAINLAND_RADIUS {
                continue;
            }
            total += 1;
            if base_height(seed, x as f32 + dx, z as f32 + dz) > SEA as f32 + 1.0 {
                land += 1;
            }
        }
    }
    land as f32 / total as f32
}

/// Radii, in blocks from a spawn candidate's centre, where the natural biome is sampled (8 bearings each, plus the
/// centre). They reach the edge of the spawn zone (flat pad, `SPAWN_ZONE` and its feather), so the stamped biome
/// only ever fills ground that already has it.
const SPAWN_PROBE_RADII: [f32; 2] = [64.0, 120.0];
/// Most the sampled ground may rise or fall inside the probe disc for a village to sit flush on it.
const SPAWN_MAX_RELIEF: f32 = 40.0;
/// Highest the spawn ground may stand over the sea: a village belongs on lowland, not in a mountain range.
const SPAWN_MAX_HEIGHT: f32 = 46.0;
/// Fewest probe points (of 17) that must share the centre's biome for a site to count as that biome's country.
const SPAWN_MIN_SAME: usize = 12;

/// Where the spawn plaza stands and what biome its village has.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct SpawnChoice {
    pub x: i32,
    pub z: i32,
    pub biome: Biome,
}

/// The biome of the country at a spawn candidate, when it is one biome all round and flat enough for a village:
/// the centre and the probe ring all give the same `climate_biome`, the ground stays within `SPAWN_MAX_RELIEF` and
/// under `SPAWN_MAX_HEIGHT`, and the site passes the mainland test. `None` when any of that fails.
fn site_biome(seed: u64, x: i32, z: i32, min_share: f32) -> Option<Biome> {
    let ground = site_ground(seed, x, z, Kind::SpawnPlaza.radius());
    if ground < SEA as f32 + SPAWN_MIN_HEIGHT || ground > SEA as f32 + SPAWN_MAX_HEIGHT {
        return None;
    }
    let at = |px: f32, pz: f32| {
        let h = base_height(seed, px, pz);
        (
            h,
            climate_biome(seed, px, pz, (h - SEA as f32).round() as i32),
        )
    };
    let (h0, centre) = at(x as f32, z as f32);
    if !is_spawn_biome(centre) && centre != Biome::Cherry && centre != Biome::OldGrowth {
        return None;
    }
    if !is_spawn_biome(centre) {
        return None;
    }
    let (mut lo, mut hi, mut same, mut n) = (h0, h0, 1usize, 1usize);
    for r in SPAWN_PROBE_RADII {
        for k in 0..8 {
            let a = k as f32 * std::f32::consts::FRAC_PI_4;
            let (h, b) = at(x as f32 + a.cos() * r, z as f32 + a.sin() * r);
            lo = lo.min(h);
            hi = hi.max(h);
            n += 1;
            if b == centre {
                same += 1;
            }
        }
    }
    debug_assert_eq!(n, 17);
    if same < SPAWN_MIN_SAME || hi - lo > SPAWN_MAX_RELIEF || lo < SEA as f32 - 1.0 {
        return None;
    }
    (land_share(seed, x, z) >= min_share).then_some(centre)
}

/// The search runs this many blocks past the nearest suitable site and the seed picks among the biomes found in that
/// band. Wide enough that most seeds have a few to pick from, narrow enough to keep the village near the origin.
const SPAWN_PICK_BAND: i32 = 192;

fn search_spawn(seed: u64) -> SpawnChoice {
    // The nearest site of each biome class, in search order.
    let mut found: Vec<SpawnChoice> = Vec::new();
    let mut first_any: Option<SpawnChoice> = None;
    let mut first_r: Option<i32> = None;
    let mut r = 0;
    while r <= SPAWN_SEARCH_MAX {
        let n = if r == 0 {
            1
        } else {
            ((std::f32::consts::TAU * r as f32) / SPAWN_SEARCH_STEP as f32).ceil() as i32
        };
        for k in 0..n {
            let a = k as f32 / n as f32 * std::f32::consts::TAU;
            let (x, z) = (
                (a.cos() * r as f32).round() as i32,
                (a.sin() * r as f32).round() as i32,
            );
            // The origin may be a coast (`ORIGIN_SHARE`); any other site must be real mainland.
            let share = if r == 0 { ORIGIN_SHARE } else { MAINLAND_SHARE };
            let Some(b) = site_biome(seed, x, z, share) else {
                continue;
            };
            let c = SpawnChoice { x, z, biome: b };
            first_any.get_or_insert(c);
            if !found.iter().any(|f| f.biome == b) {
                found.push(c);
            }
        }
        if first_any.is_some() && first_r.is_none() {
            first_r = Some(r);
        }
        if first_r.is_some_and(|f| r >= f + SPAWN_PICK_BAND) {
            break;
        }
        r += SPAWN_SEARCH_STEP;
    }
    if found.is_empty() {
        return first_any.unwrap_or(SpawnChoice {
            x: 0,
            z: 0,
            biome: Biome::Meadow,
        });
    }
    let mut options: Vec<SpawnChoice> = found;
    let want = spawn_biome_pick(seed);
    // A meadow hosts a marsh village only when the seed asks for one (the marsh is the village's own pond ground).
    if want == Biome::Marsh {
        if let Some(m) = options.iter().copied().find(|c| c.biome == Biome::Meadow) {
            return SpawnChoice {
                biome: Biome::Marsh,
                ..m
            };
        }
    }
    // Fixed order (by the table, not by distance), so the seed's pick does not depend on which ring found a site first.
    options.sort_by_key(|c| spawn_biome_rank(c.biome));
    // The seed's own pick wins when it is on offer; else its hash chooses among what is.
    if let Some(c) = options.iter().find(|c| c.biome == want) {
        return *c;
    }
    let i = (rand(seed ^ salt::SPAWN_BIOME, 1, 0) * options.len() as f32) as usize;
    options[i.min(options.len() - 1)]
}

thread_local! {
    static SPAWN_MEMO: std::cell::RefCell<HashMap<u64, SpawnChoice>> = std::cell::RefCell::new(HashMap::new());
}

/// Where the spawn plaza stands and the biome of its village, from the seed alone. The seed picks a biome
/// (`spawn_biome_pick`); the search runs outward from the origin in rings, in a fixed order, and takes the nearest
/// flat lowland whose natural biome is that pick, so the village stands in its biome's own country and the ground
/// round it needs no stamped patch. A pure function of the seed, so load order cannot change it; cached per seed.
pub fn spawn_choice(seed: u64) -> SpawnChoice {
    if let Some(c) = SPAWN_MEMO.with(|m| m.borrow().get(&seed).copied()) {
        return c;
    }
    let c = search_spawn(seed);
    SPAWN_MEMO.with(|m| m.borrow_mut().insert(seed, c));
    c
}

/// Where the spawn plaza stands (see `spawn_choice`).
pub fn spawn_site(seed: u64) -> (i32, i32) {
    let c = spawn_choice(seed);
    (c.x, c.z)
}

/// Average land height over a landmark's footprint, so one bump under the centre cannot bury or strand it.
fn site_ground(seed: u64, x: i32, z: i32, radius: f32) -> f32 {
    let mut sum = base_height(seed, x as f32, z as f32);
    for k in 0..8 {
        let a = k as f32 * std::f32::consts::FRAC_PI_4;
        sum += base_height(
            seed,
            x as f32 + a.cos() * radius * 0.7,
            z as f32 + a.sin() * radius * 0.7,
        );
    }
    sum / 9.0
}
impl WorldPlan {
    pub fn new(seed: u64) -> Self {
        // The plaza stands on flat lowland whose natural biome is the village's (`spawn_choice`).
        Self::at(seed, spawn_choice(seed))
    }
    /// The plan with the plaza on the origin, whatever is there. For tests and tools of generic terrain code that
    /// measure a fixed window round the origin (seams, water, shores): the game itself uses `new`.
    pub fn new_at_origin(seed: u64) -> Self {
        Self::at(
            seed,
            SpawnChoice {
                x: 0,
                z: 0,
                biome: spawn_biome_pick(seed),
            },
        )
    }
    fn at(seed: u64, choice: SpawnChoice) -> Self {
        let SpawnChoice {
            x: sx,
            z: sz,
            biome: spawn_biome,
        } = choice;
        let spawn_ground = site_ground(seed, sx, sz, Kind::SpawnPlaza.radius())
            .max(SEA as f32 + 6.0)
            .round();
        let mut landmarks = vec![Landmark {
            kind: Kind::SpawnPlaza,
            x: sx,
            z: sz,
            radius: Kind::SpawnPlaza.radius(),
            ground: spawn_ground,
        }];
        let mut routes = vec![];
        // Rings outward from spawn: 3 landmarks about 600 blocks out, then 4 about 1300 out.
        for (i, kind) in UNIQUE.iter().enumerate() {
            let (ring, slot, slots) = if i < 3 { (1, i, 3) } else { (2, i - 3, 4) };
            let dist0 = if ring == 1 { 600.0 } else { 1300.0 };
            let mut best: Option<(f32, Landmark)> = None;
            for attempt in 0..24 {
                // try 24 sites, keep the one that suits it best
                let r1 = rand(seed ^ salt::LANDMARK_RING_ANGLE, i as i32, attempt);
                let r2 = rand(seed ^ salt::LANDMARK_RING_DIST, i as i32, attempt);
                let angle = (slot as f32 + 0.15 + 0.7 * r1) / slots as f32 * std::f32::consts::TAU
                    + ring as f32 * 0.9;
                let dist = dist0 * (0.8 + 0.4 * r2);
                let (x, z) = ((angle.cos() * dist) as i32, (angle.sin() * dist) as i32);
                let ground = site_ground(seed, x, z, kind.radius());
                // The rings are laid round the world's origin, but the spawn can stand a few hundred blocks from it
                // (it is searched for), so a site can land on the plaza and its ramp. Such a site loses to any other.
                let spawn_gap = ((x - sx) as f32).hypot((z - sz) as f32);
                let too_close = spawn_gap
                    < Kind::SpawnPlaza.radius() * Kind::SpawnPlaza.blend_outer()
                        + kind.radius() * 3.0;
                let s = kind.score(ground) - if too_close { 1000.0 } else { 0.0 };
                if best.as_ref().is_none_or(|b| s > b.0) {
                    best = Some((
                        s,
                        Landmark {
                            kind: *kind,
                            x,
                            z,
                            radius: kind.radius(),
                            ground: ground.max(SEA as f32 + 2.0).round(),
                        },
                    ));
                }
            }
            landmarks.push(best.unwrap().1);
        }
        // Trails: every landmark links to its nearest neighbour that is closer to spawn.
        for i in 1..landmarks.len() {
            let me = &landmarks[i];
            let my_d = (((me.x - sx) as f32).powi(2) + ((me.z - sz) as f32).powi(2)).sqrt();
            let mut near = (0, f32::MAX);
            for (j, o) in landmarks.iter().enumerate() {
                let od = (((o.x - sx) as f32).powi(2) + ((o.z - sz) as f32).powi(2)).sqrt();
                if j == i || od >= my_d {
                    continue;
                }
                let d = (((me.x - o.x) as f32).powi(2) + ((me.z - o.z) as f32).powi(2)).sqrt();
                if d < near.1 {
                    near = (j, d);
                }
            }
            routes.push((near.0, i));
        }
        // Each route first tries the grade cap. A route the cap cuts off gets a steep fallback, at a high cost per step,
        // so every landmark pair that can be joined by land is joined.
        let mut steep = Vec::with_capacity(routes.len());
        let trails: Vec<Vec<(f32, f32)>> = routes
            .iter()
            .map(|&(a, b)| {
                let line = route_on_land(seed, &landmarks, a, b, ROUTE_MAX_GRADE);
                steep.push(line.is_empty());
                if line.is_empty() {
                    carve_switchbacks(seed, &route_on_land(seed, &landmarks, a, b, f32::INFINITY))
                } else {
                    line
                }
            })
            .collect();
        // Corners at the route's joints are rounded, so a trail turns the way a path does. Steep fallback routes keep
        // their switchbacks: rounding them would cut the corners and put the path on the steep ground.
        let trails: Vec<Vec<(f32, f32)>> = trails
            .into_iter()
            .zip(steep.iter())
            .map(|(line, &steep)| {
                if steep {
                    return line;
                }
                // Rounding a corner can cut it into the sea at a shore. Such a route keeps its raw cell path, which
                // the route search already checked to be dry (its steps and their middles are land).
                let smooth = chaikin(&line, 2);
                if smooth
                    .iter()
                    .any(|&(x, z)| coarse_height(seed, x, z) < SEA as f32)
                {
                    line
                } else {
                    smooth
                }
            })
            .collect();
        // The routes were laid out in a warped space; put them where the ground really is, then level them on the
        // ground there as it is carved (rivers, gullies, valleys, landmark pads): the profile must follow what
        // the player walks on. The ground comes from a terrain over this plan without its trails.
        let trails: Vec<Vec<(f32, f32)>> = trails
            .iter()
            .map(|l| l.iter().map(|&q| unwarp(seed, q)).collect())
            .collect();
        let bare = std::sync::Arc::new(Self {
            seed,
            spawn: &NO_SPAWN,
            spawn_biome,
            landmarks: landmarks.clone(),
            routes: routes.clone(),
            trails: Vec::new(),
            steep: Vec::new(),
            trail_index: TrailIndex::default(),
        });
        let terrain = crate::terrain::Terrain::new(bare);
        let ground = |x: f32, z: f32| terrain.trail_ground_height(x, z);
        let profiles: Vec<TrailProfile> =
            trails.iter().map(|l| trail_profile(&ground, l)).collect();
        let segs = trail_segments(&profiles);
        let trail_index = TrailIndex::new(&trails, &segs);
        Self {
            seed,
            spawn: &NO_SPAWN,
            spawn_biome,
            landmarks,
            routes,
            trails,
            steep,
            trail_index,
        }
    }
    /// How many routes land can join with no grade limit at all. The plan's trails should match this count.
    pub fn joinable_routes(&self) -> usize {
        self.routes
            .iter()
            .filter(|&&(a, b)| {
                !route_on_land(self.seed, &self.landmarks, a, b, f32::INFINITY).is_empty()
            })
            .count()
    }
    /// `with_spawn` with the plaza on the origin (`new_at_origin`), for tests that pin world coordinates.
    pub fn with_spawn_at_origin(seed: u64, spawn: &'static dyn SpawnContent) -> Self {
        let plan = Self {
            spawn,
            ..Self::new_at_origin(seed)
        };
        spawn.approaches(seed, &plan.trail_bearings(crate::content::APPROACH_RADIUS));
        plan
    }
    /// The same plan with the game's spawn content. The plan itself does not depend on the content.
    pub fn with_spawn(seed: u64, spawn: &'static dyn SpawnContent) -> Self {
        let plan = Self {
            spawn,
            ..Self::new(seed)
        };
        spawn.approaches(seed, &plan.trail_bearings(crate::content::APPROACH_RADIUS));
        plan
    }
    /// The bearings (radians, `atan2(dz, dx)`) at which a trail's centre line crosses the circle of `radius` blocks
    /// round the spawn landmark, in increasing order. Crossings within 8 degrees of each other count as one.
    pub fn trail_bearings(&self, radius: f32) -> Vec<f32> {
        const STEPS: usize = 720;
        let (cx, cz) = (self.landmarks[0].x as f32, self.landmarks[0].z as f32);
        let td: Vec<f32> = (0..STEPS)
            .map(|i| {
                let a = i as f32 / STEPS as f32 * std::f32::consts::TAU;
                self.trail_distance(cx + radius * a.cos(), cz + radius * a.sin())
            })
            .collect();
        let mut found: Vec<(f32, f32)> = Vec::new();
        for i in 0..STEPS {
            let (prev, next) = (td[(i + STEPS - 1) % STEPS], td[(i + 1) % STEPS]);
            if td[i] < 2.5 && td[i] <= prev && td[i] < next {
                found.push((i as f32 / STEPS as f32 * std::f32::consts::TAU, td[i]));
            }
        }
        // Keep the nearer of two crossings less than 8 degrees apart.
        let min_gap = 8.0f32.to_radians();
        let mut out: Vec<(f32, f32)> = Vec::new();
        for (a, d) in found {
            match out.last_mut() {
                Some(last) if a - last.0 < min_gap => {
                    if d < last.1 {
                        *last = (a, d);
                    }
                }
                _ => out.push((a, d)),
            }
        }
        if out.len() > 1 && out[0].0 + std::f32::consts::TAU - out[out.len() - 1].0 < min_gap {
            out.pop();
        }
        let mut bearings: Vec<f32> = out
            .into_iter()
            .map(|(a, _)| {
                if a > std::f32::consts::PI {
                    a - std::f32::consts::TAU
                } else {
                    a
                }
            })
            .collect();
        bearings.sort_by(f32::total_cmp);
        bearings
    }
    /// `trail_distance`, answered only where it can matter: the exact value when it is under `limit`,
    /// and `f32::MAX` otherwise. A point farther than `limit` from every trail is skipped early.
    /// The terrain asks with `limit` = 12, where every answer it uses is a comparison against a value under 12.
    pub fn trail_distance_within(&self, x: f32, z: f32, limit: f32) -> f32 {
        self.trail_ground_within(x, z, limit)
            .map_or(f32::MAX, |(d, _)| d)
    }
    /// `trail_ground`, answered only where it can matter (see `trail_distance_within`).
    pub fn trail_ground_within(&self, x: f32, z: f32, limit: f32) -> Option<(f32, f32)> {
        let reach = limit;
        if !self.trail_index.may_be_near(x, z) {
            return None;
        }
        let near = self
            .trail_index
            .near(x, z, reach)
            .any(|seg| seg_hit(x, z, seg).0 <= reach);
        if near {
            self.trail_ground(x, z)
        } else {
            None
        }
    }
    /// Distance in blocks from (x, z) to the nearest walkable trail centre line, with a gentle wander, and the
    /// profile height the trail's ground is pulled to at that nearest point. `None` when no walkable trail segment
    /// is within `TRAIL_QUERY` blocks. Cut sections of a trail are not in the index, so they give no answer.
    pub fn trail_ground(&self, x: f32, z: f32) -> Option<(f32, f32)> {
        let (wx, wz) = (x, z);
        let near = self
            .trail_index
            .near(wx, wz, TRAIL_QUERY)
            .map(|seg| seg_hit(wx, wz, seg).0)
            .fold(f32::MAX, f32::min);
        if near == f32::MAX {
            return None;
        }
        // Where two legs of a trail pass close, their heights are averaged with weights that fall to zero `SOFT_BAND`
        // blocks past the nearest leg, so the ground never jumps from one leg's height to the other's.
        let (mut wsum, mut hsum) = (0.0f32, 0.0f32);
        for seg in self.trail_index.near(wx, wz, TRAIL_QUERY) {
            let (d, h) = seg_hit(wx, wz, seg);
            let t = 1.0 - (d - near) / SOFT_BAND;
            if t > 0.0 {
                let w = t * t;
                wsum += w;
                hsum += w * h;
            }
        }
        Some((near, hsum / wsum))
    }
    /// How many blocks of trail are walkable (in the index) and how many the routes have in all (tests and tools).
    #[doc(hidden)]
    pub fn trail_coverage(&self) -> (usize, usize) {
        let walk = self
            .trail_index
            .cells
            .iter()
            .flatten()
            .map(|s| {
                (
                    s.a.0.to_bits(),
                    s.a.1.to_bits(),
                    s.b.0.to_bits(),
                    s.b.1.to_bits(),
                )
            })
            .collect::<std::collections::HashSet<_>>()
            .len();
        let all: f32 = self
            .trails
            .iter()
            .map(|l| {
                l.windows(2)
                    .map(|w| (w[1].0 - w[0].0).hypot(w[1].1 - w[0].1))
                    .sum::<f32>()
            })
            .sum();
        (walk, all.round() as usize)
    }
    /// Distance in blocks from (x, z) to the nearest walkable trail centre line (see `trail_ground`).
    /// Exact for distances under `TRAIL_QUERY` blocks; `f32::MAX` when no trail segment is that near.
    pub fn trail_distance(&self, x: f32, z: f32) -> f32 {
        self.trail_ground(x, z).map_or(f32::MAX, |(d, _)| d)
    }
}
