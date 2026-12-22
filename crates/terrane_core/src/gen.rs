//! Turns the world plan into blocks, one chunk at a time, at any level of detail.
//! A chunk never looks at another chunk, so chunks can be generated in any order or in parallel.
use crate::block::BlockId;
use crate::{
    block::{Axis, Block as B},
    chunk::{idx, Chunk},
    content::SpawnContent,
    noise::rand,
    plan::{Kind, Landmark, WorldPlan},
    salt,
    terrain::{Biome, Column, Surface, Terrain, MAX_TREE_DENSITY},
    tree::{self, Tree, MAX_HEIGHT, MAX_REACH},
    ChunkPos, CS, CS3, SEA,
};

/// A coarse leaf cell needs at least 1 / this share of its blocks to be leaf (see `plant_trees`).
const COARSE_LEAF_SHARE_DIV: u16 = 4;
use std::{
    collections::HashMap,
    sync::{Arc, Mutex, MutexGuard},
};

/// Column sets by (lod, chunk x, chunk z). Each set is the 32x32 columns under one chunk footprint.
type ColumnMap = HashMap<(u8, i32, i32), Arc<Vec<Column>>>;
/// The raw surfaces of each column set's own 32 x 32 columns, for `TERRANE_RING_FROM_CACHE` (see `Generator::columns`).
type SurfaceMap = HashMap<(u8, i32, i32), Arc<Vec<Surface>>>;
/// A neighbour set's footprint (`cx`, `cz`) and its cached surfaces.
type NearSet = ((i32, i32), Arc<Vec<Surface>>);
/// Tree-candidate columns by block (x, z). Chunks stacked above one another ask for the same cells.
const TREE_CACHE_CELLS: usize = 1 << 16;
/// The farthest the shore rules look for water, in blocks (sand reaches up to 6.75, see `Terrain::sand_reach`).
const SHORE_REACH: i32 = 7;
/// The tree cache is split into this many locks, so threads that plant trees at once do not queue on one.
const TREE_SHARDS: usize = 16;
/// The view needs about 845 column sets (13x13 per level, 5 levels). 2048 holds it with room to move, about 24 MB at the cap.
const COLUMN_CACHE_SETS: usize = 2048;
/// Surface grids kept for `TERRANE_RING_FROM_CACHE` (about 20 KB each, so about 10 MB at the cap; 2048 measured no better on `bench 7`).
const SURFACE_CACHE_SETS: usize = 512;
/// Exact water depths kept by world corner point for `seabed::water_depths` (about 1.6 MB of entries at the cap).
const CORNER_DEPTH_POINTS: usize = 1 << 16;

/// Whether `water_depths` reads its exact border corners through `Generator::corner_depths`
/// (`TERRANE_WATER_DEPTH_CACHE=off` samples them every time, as before). The values are the same either way.
fn corner_cache_on() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| !std::env::var_os("TERRANE_WATER_DEPTH_CACHE").is_some_and(|v| v == "off"))
}

/// Whether `TERRANE_RING_FROM_CACHE=1` reads a column set's outer samples from its neighbours' cached surfaces instead
/// of sampling them again. Off by default until a PC bench. `Terrain::surface` is a pure function of the position, so
/// the world is the same either way (audit 11 Dec, `docs/audits/AUDIT_WORLDGEN_2026-12-11.md` #1).
fn ring_from_cache_on() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| std::env::var_os("TERRANE_RING_FROM_CACHE").is_some_and(|v| v == "1"))
}
/// The lowest whole-block ground in the 3x3 window of `hs` centred on (`i`, `k`). `hs` is the padded
/// grid of ground heights (row length `n`), so the window is always inside it.
fn window_low(hs: &[Surface], n: usize, i: usize, k: usize) -> i32 {
    let mut low = i32::MAX;
    for b in k - 1..=k + 1 {
        for a in i - 1..=i + 1 {
            low = low.min(hs[a + b * n].h.floor() as i32);
        }
    }
    low
}
/// Side of the cell that holds one possible tree (`plant_trees`).
const TREE_GRID: i32 = 7;
/// Where a river steps down, the higher water spills over the lip onto the lower: a column of flowing water stands
/// on the lower side, full blocks with amount 7 on top, so the step reads as a short fall instead of a wall of
/// still water. These are exactly the blocks the fluid rule settles to (`fluid.rs`), so an edit beside a fall changes
/// nothing it does not touch (`tests/river_fluid.rs`). Level 0 only; `cols` holds each column's `fall`.
fn add_falls(d: &mut [BlockId], cols: &[Column], oy: i32) {
    for (c_idx, c) in cols.iter().enumerate() {
        if c.fall == 0 {
            continue;
        }
        let (i, k) = (c_idx % CS, c_idx / CS);
        let top = c.water + c.fall as i32;
        for y in c.water + 1..=top {
            let j = y - oy;
            if !(0..CS as i32).contains(&j) {
                continue;
            }
            let cell = &mut d[idx(i, j as usize, k)];
            if *cell == B::Air as BlockId {
                // What the fluid rule settles to: 7 beside the upper source, 8 under water.
                let amount = if y == top { 7 } else { 8 };
                *cell = crate::block::flow_block(amount).unwrap_or(B::Water as BlockId);
            }
        }
    }
}

/// The index in a chunk's dense cells of block (`i`, `j`, `k`), or `None` when it lies outside the chunk.
fn in_chunk(i: i32, j: i32, k: i32) -> Option<usize> {
    let inside = |v: i32| (0..CS as i32).contains(&v);
    (inside(i) && inside(j) && inside(k)).then(|| idx(i as usize, j as usize, k as usize))
}

/// Locks one of the caches. A cache entry is written whole (an insert or a clear), so a thread that panicked while
/// holding the lock cannot leave one half-written. The data is still good, so the lock is taken back, rather than
/// letting one poisoned lock panic every later generation.
trait LockCache<T> {
    fn lock_cache(&self) -> MutexGuard<'_, T>;
}

impl<T> LockCache<T> for Mutex<T> {
    fn lock_cache(&self) -> MutexGuard<'_, T> {
        self.lock().unwrap_or_else(|poisoned| poisoned.into_inner())
    }
}

/// Entry counts of the generator's caches (see `Generator::cache_counts`).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct CacheCounts {
    pub column_sets: usize,
    pub columns_per_set: usize,
    pub tree_cells: usize,
    pub column_bytes: usize,
}

/// Whether `TERRANE_DRY_MEMO=1` caches `cell_is_dry` per cell. Off by default. The answer is the same either way.
fn dry_memo_on() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| std::env::var_os("TERRANE_DRY_MEMO").is_some_and(|v| v == "1"))
}

/// Cells kept per thread by `cell_is_dry` when the memo is on.
const DRY_MEMO_MAX: usize = 1 << 16;

thread_local! {
    /// `cell_is_dry` answers by (aligned x, aligned z, cell size, seed).
    static DRY_CELLS: std::cell::RefCell<HashMap<(i32, i32, i32, u64), bool>> =
        std::cell::RefCell::new(HashMap::new());
}

/// The cliff samples of each column set.
type CliffMap = HashMap<(u8, i32, i32), Option<Arc<crate::cliffs::Field>>>;
/// The shaped cells of column sets (`cliffs::Cells`).
type CellsMap = HashMap<(u8, i32, i32), Arc<crate::cliffs::Cells>>;

/// Grown trees kept before the memo starts over. A full view holds about 15,000 trees of some 160 blocks each, and
/// the chunks that share one are built close together, so this keeps most of the repeats at a few MB.
const GROWN_MAX: usize = 4096;

/// One block of a grown tree, from the foot of its trunk (`tree::MAX_REACH` and `MAX_HEIGHT` keep it in a byte).
type TreeCell = (i8, i8, i8, B, Axis);

/// `TERRANE_TREE_MEMO=0` grows every tree again for each chunk it reaches. The blocks are the same either way.
fn tree_memo_on() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| std::env::var_os("TERRANE_TREE_MEMO").is_none_or(|v| v != "0"))
}

pub struct Generator {
    pub terrain: Terrain,
    /// Trees already grown: a tree reaches several chunks, stacked and side by side, and every level draws it again.
    grown: Mutex<HashMap<Tree, Arc<[TreeCell]>>>,
    columns: Mutex<ColumnMap>,
    /// Each set's raw surfaces, filled only with `TERRANE_RING_FROM_CACHE` on.
    surfaces: Mutex<SurfaceMap>,
    /// Whether `columns` reads ring samples from `surfaces` (`TERRANE_RING_FROM_CACHE`; tests set it directly).
    pub ring_from_cache: bool,
    /// Exact water depth (water level minus whole-block ground, 0..=255) by world corner point. Filled by level 0's
    /// column ring, which samples exactly these points, and by `corner_depths`. Off with `TERRANE_WATER_DEPTH_CACHE=off`.
    corners: Option<Mutex<HashMap<(i32, i32), u8>>>,
    /// Ground samples for three-dimensional cliffs by column set (`cliffs.rs`); None where the ground is even.
    cliffs: Mutex<CliffMap>,
    /// Each set's cells with its cliffs shaped, and the same with loose rock taken out.
    shaped: Mutex<CellsMap>,
    joined: Mutex<CellsMap>,
    /// Exact ground under tree candidates, split across `TREE_SHARDS` locks by position (see `tree_column`).
    tree_cols: [Mutex<HashMap<(i32, i32), Column>>; TREE_SHARDS],
    /// The world border, if the game sets one. A chunk that does not overlap it is never generated: it is air.
    pub limit: Option<crate::bounds::Limit>,
    /// Authored boxes the game hands in (`zone.rs`): where one reaches, its chunks stand in for the terrain.
    pub zones: Vec<Arc<crate::zone::LazyZone>>,
    /// While set, everything outside the zones reads as air and nothing of the world is generated, so a staged scene
    /// stands alone (see `set_only_zones`).
    pub only_zones: std::sync::atomic::AtomicBool,
    /// Levels 2 and up take the lowest fine ground near the sea exactly, so no coarse cell hides fine water
    /// (`TERRANE_FINE_WATER=1`). Off by default: terrain stays as it was, and the exact search costs load time.
    pub exact_near_sea: bool,
    /// An authored world (`World::with_blocks`): the block at each world cell comes from this function instead of the
    /// terrain. Coarse chunks sample it at each coarse cell's lowest corner. Same for every seed and load order.
    pub authored: Option<BlockFn>,
}

/// One column of an authored world: `f(x, z, y0, step, out)` fills `out[i]` with the block at (x, y0 + i * step, z).
/// A column at a time, so the game works out each column once per chunk. Must be pure: generation runs on many threads.
pub type BlockFn = Arc<dyn Fn(i32, i32, i32, i32, &mut [BlockId]) + Send + Sync>;

impl Generator {
    pub fn new(plan: Arc<WorldPlan>) -> Self {
        Self {
            terrain: Terrain::new(plan),
            grown: Mutex::new(HashMap::new()),
            columns: Mutex::new(HashMap::new()),
            surfaces: Mutex::new(HashMap::new()),
            ring_from_cache: ring_from_cache_on(),
            corners: corner_cache_on().then(|| Mutex::new(HashMap::new())),
            cliffs: Mutex::new(HashMap::new()),
            shaped: Mutex::new(HashMap::new()),
            joined: Mutex::new(HashMap::new()),
            tree_cols: std::array::from_fn(|_| Mutex::new(HashMap::new())),
            limit: None,
            zones: Vec::new(),
            only_zones: std::sync::atomic::AtomicBool::new(false),
            exact_near_sea: std::env::var("TERRANE_FINE_WATER").is_ok_and(|v| v == "1"),
            authored: None,
        }
    }
    /// The exact water depth at each world point in `pts` (water level minus whole-block ground, 0..=255), the value
    /// `terrain.surface` gives there. Points already known (shared chunk borders, level 0's ring) are not sampled again.
    pub fn corner_depths(&self, pts: &[(i32, i32)]) -> Vec<u8> {
        let exact = |(x, z): (i32, i32)| {
            let s = self.terrain.surface(x as f32, z as f32);
            (s.water - s.h.floor() as i32).clamp(0, 255) as u8
        };
        let Some(m) = &self.corners else {
            return pts.iter().map(|&p| exact(p)).collect();
        };
        let mut out: Vec<Option<u8>> = {
            let map = m.lock_cache();
            pts.iter().map(|p| map.get(p).copied()).collect()
        };
        let mut fresh = Vec::new();
        for (o, &p) in out.iter_mut().zip(pts) {
            if o.is_none() {
                let d = exact(p);
                *o = Some(d);
                fresh.push((p, d));
            }
        }
        if !fresh.is_empty() {
            let mut map = m.lock_cache();
            if map.len() > CORNER_DEPTH_POINTS {
                map.clear();
            }
            map.extend(fresh);
        }
        out.into_iter().map(|d| d.unwrap_or(0)).collect()
    }
    /// Whether `pos` lies wholly past the world border, so it is not generated and reads as air.
    pub fn outside(&self, pos: ChunkPos) -> bool {
        let size = CS as i32 * pos.cell();
        pos.y * size >= crate::BUILD_TOP_Y
            || (pos.y + 1) * size <= crate::BUILD_MIN_Y
            || self.limit.is_some_and(|l| !l.contains_chunk(pos))
            || (self.only_zones.load(std::sync::atomic::Ordering::Relaxed) && !self.in_zone(pos))
    }
    /// Show only the zones: the rest of the world reads as air until this is turned off again.
    pub fn set_only_zones(&self, on: bool) {
        self.only_zones
            .store(on, std::sync::atomic::Ordering::Relaxed);
    }
    /// The 32x32 columns under a chunk. Shared by every chunk stacked above the same ground.
    pub fn columns(&self, lod: u8, cx: i32, cz: i32) -> Arc<Vec<Column>> {
        if let Some(c) = self.columns.lock_cache().get(&(lod, cx, cz)) {
            return c.clone();
        }
        let cell = 1i32 << lod;
        let (ox, oz) = (cx * CS as i32 * cell, cz * CS as i32 * cell);
        let n = CS + 2;
        let blank = Surface {
            h: 0.0,
            on_trail: false,
            path_step: false,
            trail_coarse: false,
            trail_near: false,
            water: SEA,
            water_near: SEA,
        };
        // With `ring_from_cache`, a sample that falls inside a neighbour set already in memory is read from it.
        // Every set of a level samples the same lattice (column `g` sits at `g * cell + cell / 2`), so the value is
        // the one `surface` would give. Only the eight neighbours can hold a ring sample: the ring is at most
        // `SHORE_REACH` blocks wide, less than a chunk.
        let near_sets: Vec<NearSet> = if self.ring_from_cache {
            let map = self.surfaces.lock_cache();
            (-1..=1)
                .flat_map(|dz| (-1..=1).map(move |dx| (dx, dz)))
                .filter(|&d| d != (0, 0))
                .filter_map(|(dx, dz)| {
                    map.get(&(lod, cx + dx, cz + dz))
                        .map(|g| ((cx + dx, cz + dz), g.clone()))
                })
                .collect()
        } else {
            Vec::new()
        };
        let cs = CS as i32;
        let sample = |gx: i32, gz: i32| -> Surface {
            let set = (gx.div_euclid(cs), gz.div_euclid(cs));
            if let Some((_, g)) = near_sets.iter().find(|(k, _)| *k == set) {
                return g[(gx - set.0 * cs) as usize + (gz - set.1 * cs) as usize * CS];
            }
            self.terrain
                .surface((gx * cell + cell / 2) as f32, (gz * cell + cell / 2) as f32)
        };
        let mut hs = vec![blank; n * n];
        for k in 0..n {
            for i in 0..n {
                hs[i + k * n] = sample(cx * cs + i as i32 - 1, cz * cs + k as i32 - 1);
            }
        }
        // Level 0's ring samples sit on whole block points, the same points as the border corners of this chunk's water
        // grid, so their depths are kept for `corner_depths` instead of being sampled again.
        if lod == 0 {
            if let Some(m) = &self.corners {
                let mut map = m.lock_cache();
                if map.len() > CORNER_DEPTH_POINTS {
                    map.clear();
                }
                for k in 0..n {
                    for i in 0..n {
                        if (1..=CS).contains(&i) && (1..=CS).contains(&k) {
                            continue;
                        }
                        let s = hs[i + k * n];
                        let d = (s.water - s.h.floor() as i32).clamp(0, 255) as u8;
                        map.insert((cx * cs + i as i32 - 1, cz * cs + k as i32 - 1), d);
                    }
                }
            }
        }
        if self.ring_from_cache {
            let own: Vec<Surface> = (1..=CS)
                .flat_map(|k| (1..=CS).map(move |i| (i, k)))
                .map(|(i, k)| hs[i + k * n])
                .collect();
            let mut map = self.surfaces.lock_cache();
            if map.len() > SURFACE_CACHE_SETS {
                map.clear();
            }
            map.insert((lod, cx, cz), Arc::new(own));
        }
        // Whether each column within `SHORE_REACH` blocks of the footprint is under water, on this level's own grid.
        // The shore rules (sand, bank trees, marsh clay) ask about the columns round each one; reading this grid
        // instead of computing those heights again is most of what a column costs near water. The ring inside `hs`
        // is reused; only the outer ring is new.
        let pad = ((SHORE_REACH + cell - 1) / cell).max(1);
        let wide = CS + 2 * pad as usize;
        let mut wet = vec![false; wide * wide];
        for b in 0..wide {
            for a in 0..wide {
                let (hi, hk) = (a as i32 - pad + 1, b as i32 - pad + 1);
                let s = if (0..n as i32).contains(&hi) && (0..n as i32).contains(&hk) {
                    hs[hi as usize + hk as usize * n]
                } else {
                    sample(cx * cs + a as i32 - pad, cz * cs + b as i32 - pad)
                };
                wet[a + b * wide] = (s.h.floor() as i32) < s.water;
            }
        }
        let mut cols = Vec::with_capacity(CS * CS);
        for k in 1..=CS {
            for i in 1..=CS {
                let here = hs[i + k * n];
                // Block offsets round up to whole cells of this level; offsets past the grid are not answered.
                let near = |dx: i32, dz: i32| -> Option<bool> {
                    let q = |d: i32| d.signum() * ((d.abs() + cell - 1) / cell);
                    let (a, b) = (i as i32 - 1 + pad + q(dx), k as i32 - 1 + pad + q(dz));
                    let inside = |v: i32| (0..wide as i32).contains(&v);
                    (inside(a) && inside(b)).then(|| wet[a as usize + b as usize * wide])
                };
                let h = here.h;
                let d = |a: usize| (hs[a].h - h).abs();
                let slope = (d(i - 1 + k * n)
                    .max(d(i + 1 + k * n))
                    .max(d(i + (k - 1) * n))
                    .max(d(i + (k + 1) * n))
                    / cell as f32)
                    .round() as i32;
                let mut c = self.terrain.column_near(
                    ox + (i as i32 - 1) * cell + cell / 2,
                    oz + (k as i32 - 1) * cell + cell / 2,
                    here,
                    slope,
                    &near,
                );
                if cell == 1 {
                    let side = |a: usize| hs[a];
                    crate::terrain::seal_bank(
                        &mut c,
                        [
                            side(i + 1 + k * n),
                            side(i - 1 + k * n),
                            side(i + (k + 1) * n),
                            side(i + (k - 1) * n),
                        ],
                    );
                }
                // A river steps down here when a wet neighbour's water stands higher than this column's.
                if cell == 1 && c.height < c.water {
                    for a in [
                        i - 1 + k * n,
                        i + 1 + k * n,
                        i + (k - 1) * n,
                        i + (k + 1) * n,
                    ] {
                        let o = hs[a];
                        if (o.h.floor() as i32) < o.water && o.water > c.water {
                            c.fall = c.fall.max((o.water - c.water).min(8) as u8);
                        }
                    }
                }
                cols.push(c);
            }
        }
        // A coarse cell is water when any fine column under it is under water, so each column keeps the
        // lowest fine ground under it. Level 1 samples its four fine columns exactly, since its ring
        // boundary is the one that shows. Levels 2 and up reuse the centre heights already computed for
        // the 3x3 block of columns around each one, which is cheap but approximate. Level 0 keeps its
        // height. Everything here depends only on the column's position, so it is the same whichever
        // chunk asks.
        if cell == 2 {
            // Level 1's edge cells meet level 0 where the rings join, so their top is the mean of their four fine
            // heights, not the centre sample: a centre sample rounds on its own, so flat ground at a ring edge sat a
            // block off the fine columns beside it (tests/lod_match.rs). The same four samples give the exact lowest
            // fine ground and the highest water over any of them, so a cell near the water line is water wherever a
            // fine column under it is, even where a river steps down inside the cell. Inside the footprint, away
            // from the water line, the 3 x 3 window of centre samples already decides all three, and costs no extra
            // height calls: that skips three of every four samples on most of level 1.
            const NEAR_WATER: i32 = 12;
            for k in 1..=CS {
                for i in 1..=CS {
                    let col = (i - 1) + (k - 1) * CS;
                    let centre = hs[i + k * n];
                    let near = window_low(&hs, n, i, k);
                    let mut water = centre.water;
                    // A river channel a few blocks wide can run between the centre samples, so the samples also say
                    // which water lies near them.
                    let mut hint = water;
                    for b in k - 1..=k + 1 {
                        for a in i - 1..=i + 1 {
                            let f = hs[a + b * n];
                            if (f.h.floor() as i32) < f.water {
                                water = water.max(f.water);
                            }
                            hint = hint.max(f.water_near);
                        }
                    }
                    let edge = i == 1 || k == 1 || i == CS || k == CS;
                    let c = &mut cols[col];
                    let far = |w: i32| !(w - NEAR_WATER..=w + NEAR_WATER).contains(&near);
                    if !edge && far(water) && far(hint) {
                        c.low = near;
                        c.water = water;
                        continue;
                    }
                    let (x0, z0) = (ox + (i as i32 - 1) * cell, oz + (k as i32 - 1) * cell);
                    let (mut tops, mut low) = ([step_height(centre); 4], centre.h.floor() as i32);
                    let mut water = centre.water;
                    let mut wet = (centre.h.floor() as i32) < centre.water;
                    for (t, (a, b)) in [(0, 0), (1, 0), (0, 1)].into_iter().enumerate() {
                        let f = self.terrain.surface((x0 + a) as f32, (z0 + b) as f32);
                        tops[t + 1] = step_height(f);
                        low = low.min(f.h.floor() as i32);
                        if (f.h.floor() as i32) < f.water {
                            water = water.max(f.water);
                            wet = true;
                        }
                    }
                    // The middle of the four tops: any height between the two middle ones leaves the least total
                    // difference from the fine columns under the cell, so this never does worse than the mean did.
                    tops.sort_by(f32::total_cmp);
                    c.height = ((tops[1] + tops[2]) * 0.5).floor() as i32;
                    // A steep bank can lift the mean over the water: the cell then tops out at the water, as its
                    // wet fine column does.
                    if wet {
                        c.height = c.height.min(water);
                    }
                    c.low = low;
                    c.water = water;
                }
            }
        } else if cell > 2 {
            for k in 1..=CS {
                for i in 1..=CS {
                    let c = &mut cols[(i - 1) + (k - 1) * CS];
                    c.low = window_low(&hs, n, i, k);
                    if self.exact_near_sea && (SEA - 12..=SEA + 12).contains(&c.low) {
                        // Levels 2 and up: the 3x3 centre window misses dips inside the cell (up to 5 blocks at
                        // level 4), so a cell could show solid ground where a fine column under it is under water.
                        // Only this cell's own fine columns count, as at level 1. Sparse samples first; the full scan
                        // only where a dip between the samples could reach under the sea.
                        let (x0, z0) = (ox + (i as i32 - 1) * cell, oz + (k as i32 - 1) * cell);
                        let offs = |c: i32| -> Vec<i32> {
                            let mut v: Vec<i32> =
                                (0..c).filter(|&o| c <= 4 || o % (c / 4) == 0).collect();
                            if c > 4 && v.last() != Some(&(c - 1)) {
                                v.push(c - 1);
                            }
                            v
                        };
                        let (sx, sz) = (offs(cell), offs(cell));
                        let mut sparse = i32::MAX;
                        'sparse: for &b in &sz {
                            for &a in &sx {
                                let (hf, _) = self.terrain.height((x0 + a) as f32, (z0 + b) as f32);
                                sparse = sparse.min(hf.floor() as i32);
                                if sparse < SEA {
                                    break 'sparse;
                                }
                            }
                        }
                        let mut low = sparse;
                        if (SEA..SEA + 4).contains(&sparse) {
                            low = i32::MAX;
                            'scan: for b in 0..cell {
                                for a in 0..cell {
                                    let (hf, _) =
                                        self.terrain.height((x0 + a) as f32, (z0 + b) as f32);
                                    low = low.min(hf.floor() as i32);
                                    if low < SEA {
                                        break 'scan;
                                    }
                                }
                            }
                        }
                        c.low = low;
                    }
                    // The lowest water over the wet columns of the window. The highest would lift a river's upstream
                    // level over the cells downstream of it, and a lake's over the slope below it: a flat sheet
                    // floating over the ground. Too low only trims a cell's top, which the next level in shows.
                    let mut wet_low = i32::MAX;
                    for b in k - 1..=k + 1 {
                        for a in i - 1..=i + 1 {
                            let f = hs[a + b * n];
                            if (f.h.floor() as i32) < f.water {
                                wet_low = wet_low.min(f.water);
                            }
                        }
                    }
                    if wet_low != i32::MAX {
                        c.water = wet_low;
                    }
                }
            }
        }
        let cols = Arc::new(cols);
        self.put_columns(lod, cx, cz, cols.clone());
        cols
    }
    /// Stores a column set, clearing the whole cache first when it is full. Cheap and rare: the view
    /// needs far fewer sets than the cap, so the clear only happens when the view moves a long way.
    fn put_columns(&self, lod: u8, cx: i32, cz: i32, cols: Arc<Vec<Column>>) {
        let mut map = self.columns.lock_cache();
        if map.len() > COLUMN_CACHE_SETS {
            map.clear();
        }
        map.insert((lod, cx, cz), cols);
    }
    /// How many column sets and tree-candidate cells the caches hold now, and the bytes of one entry of each. For the
    /// memory log (`TERRANE_MEM_LOG`). Each cache is capped (see `put_columns` and `tree_column`).
    pub fn cache_counts(&self) -> CacheCounts {
        let sets = self.columns.lock_cache();
        let column_sets = sets.len();
        let columns_per_set: usize = sets.values().next().map_or(0, |v| v.len());
        drop(sets);
        let tree_cells = self.tree_cols.iter().map(|s| s.lock_cache().len()).sum();
        CacheCounts {
            column_sets,
            columns_per_set,
            tree_cells,
            column_bytes: std::mem::size_of::<Column>(),
        }
    }
    /// Whether the column set under chunk footprint (`lod`, `cx`, `cz`) is already in memory.
    pub fn has_columns(&self, lod: u8, cx: i32, cz: i32) -> bool {
        self.columns.lock_cache().contains_key(&(lod, cx, cz))
    }
    /// Puts a column set that was computed earlier (the disk cache has it) in memory, as `columns` would.
    pub fn insert_columns(&self, lod: u8, cx: i32, cz: i32, cols: Vec<Column>) {
        self.put_columns(lod, cx, cz, Arc::new(cols));
    }
    /// The authored chunk for `pos`, if a zone reaches it.
    /// Whether a zone's box reaches this chunk (at any detail), without building the zone.
    pub fn in_zone(&self, pos: ChunkPos) -> bool {
        self.zones.iter().any(|z| z.overlaps(pos))
    }
    pub fn zone_chunk(&self, pos: ChunkPos) -> Option<Chunk> {
        self.zones.iter().find_map(|z| z.chunk(pos))
    }
    pub fn generate(&self, pos: ChunkPos) -> Chunk {
        if let Some(c) = self.zone_chunk(pos) {
            return c;
        }
        if self.outside(pos) {
            return Chunk::uniform(B::Air as BlockId);
        }
        if let Some(f) = &self.authored {
            return authored_chunk(f, pos);
        }
        self.build(pos, true)
    }
    /// The same chunk as `generate`, but never takes the cheap exits. Tests use it to prove the exits change nothing.
    pub fn generate_exact(&self, pos: ChunkPos) -> Chunk {
        self.build(pos, false)
    }
    fn build(&self, pos: ChunkPos, exits: bool) -> Chunk {
        let cell = pos.cell();
        let (ox, oy, oz) = pos.origin();
        let span = CS as i32 * cell;
        let plan = &self.terrain.plan;
        let cols = self.columns(pos.lod, pos.x, pos.z);
        let (mut lo, hi) = cols.iter().fold((i32::MAX, i32::MIN), |(a, b), c| {
            (a.min(c.low), b.max(c.height).max(c.water))
        });
        // The ways under rock bridges (`continent::underpass`), on the two finest levels. They can lie far under
        // their column's top, so they join the deep-rock test below.
        let hollows = self.hollows(pos, &cols);
        for &(_, y, _) in &hollows {
            lo = lo.min(y);
        }
        // Cliffs stand out past their own columns, so they move both ends of the tests below.
        let cliffs = self.cliff_field(pos);
        let mut hi = hi;
        if let Some(f) = &cliffs {
            (lo, hi) = (lo.min(f.min), hi.max(f.max));
        }
        let near: Vec<&Landmark> = plan
            .landmarks
            .iter()
            .filter(|l| {
                let r = if l.kind == Kind::SpawnPlaza {
                    l.radius.max(plan.spawn.reach())
                } else {
                    l.radius
                } as i32
                    + 2;
                l.x + r >= ox
                    && l.x - r < ox + span
                    && l.z + r >= oz
                    && l.z - r < oz + span
                    && oy < l.ground as i32 + 80
                    && oy + span > l.ground as i32 - 2
            })
            .collect();
        // Natural terrain stops at NATURAL_FLOOR_Y: a chunk wholly under it is empty, so it costs nothing to make,
        // mesh or keep. A coarse chunk that straddles the floor stays whole stone, so the floor is a chunk edge.
        if oy + span <= crate::NATURAL_FLOOR_Y && near.is_empty() {
            return Chunk::uniform(B::Air as BlockId);
        }
        if exits && near.is_empty() {
            // cheap exits: all sky, or all deep rock
            // A tree on higher ground just outside the footprint can lean its crown in, so sky is only sky when no
            // tree within reach grows this high (valley walls put that ground far above the chunk's own columns).
            // Trees are only planted up to level 2 (`plant_trees`); coarser levels need no look.
            if oy > hi + 16 && (pos.lod > 2 || !self.tree_reaches(ox, oy, oz, span)) {
                return Chunk::uniform(B::Air as BlockId);
            }
            // Deep rock is plain stone only where the columns hold no rock or slate variant (`build` fills those).
            if oy + span < lo - 4 * cell && cols.iter().all(|c| c.rock == 0 && c.deep == 0) {
                return Chunk::uniform(B::Stone as BlockId);
            }
        }
        // Filled one layer (one height `j`) at a time, so each layer is a contiguous run of the buffer and the
        // column index `i + k * CS` runs along it. Every block depends only on its column and its height, so
        // the order of writes does not change the result. The per-column values are split into flat arrays
        // first, so the inner loop is plain selects over arrays and can run as SIMD.
        let mut low = [0i32; CS * CS];
        let mut top = [0 as BlockId; CS * CS];
        let mut under = [0 as BlockId; CS * CS];
        let mut rock = [0 as BlockId; CS * CS];
        let mut deep = [0 as BlockId; CS * CS];
        let mut height = [0i32; CS * CS];
        let mut wet = [0i32; CS * CS];
        let stone_id = B::Stone as BlockId;
        for (c_idx, c) in cols.iter().enumerate() {
            low[c_idx] = c.low;
            wet[c_idx] = c.water;
            height[c_idx] = c.height;
            // A cover (forest floor, coarse dirt, exposed rock) shows on the top; `top` still says what the column is.
            top[c_idx] = if c.cover != 0 {
                c.cover
            } else {
                c.top as BlockId
            };
            let band = if c.rock != 0 { c.rock } else { stone_id };
            rock[c_idx] = band;
            deep[c_idx] = if c.deep != 0 { c.deep } else { band };
            under[c_idx] = match c.top {
                B::Sand => B::Sand as BlockId,
                // Snow ground sits on snow, so steps in a snow slope show white sides, not dirt (audit 12 Dec 2026).
                B::Snow => B::Snow as BlockId,
                B::Stone | B::DarkStone => band,
                _ => B::Dirt as BlockId,
            };
        }
        let (water, air) = (B::Water as BlockId, B::Air as BlockId);
        // A coarse cell spans `cell` blocks, so a full water cell would put the surface at the cell's top, up to
        // `cell - 1` blocks over the true level `w + 1` (a level-5 sea sat at 64, not 48). The top water cell is a
        // flowing amount instead, the share of the cell under the true surface in eighths, so every level of detail
        // draws its water at the fine level, within an eighth of a cell. The fine level (cell 1) is unchanged.
        let top_water = |y: i32, w: i32| -> BlockId {
            if cell == 1 || y + cell <= w + 1 {
                return water;
            }
            let a = (((w + 1 - y) * 8 + cell / 2) / cell).clamp(1, 8) as u8;
            if a == 8 {
                water
            } else {
                crate::block::flow_block(a).unwrap_or(water)
            }
        };
        // The stone band: slate below `SLATE_DEPTH`, otherwise the column's own rock (plain stone by default).
        let slate_y = crate::terrain::SLATE_DEPTH;
        let mut d = vec![0 as BlockId; CS3];
        for (j, layer) in d.chunks_exact_mut(CS * CS).enumerate() {
            let y = oy + j as i32 * cell;
            let columns = layer
                .iter_mut()
                .zip(low.iter())
                .zip(height.iter())
                .zip(wet.iter());
            let bands = rock.iter().zip(deep.iter());
            for (((((out, &lo), &hi), &w), (&t, &u)), (&r, &dp)) in
                columns.zip(top.iter().zip(under.iter())).zip(bands)
            {
                *out = if y <= w && y + cell - 1 > lo {
                    top_water(y, w)
                } else if y > hi {
                    air
                } else if y + cell > hi {
                    t
                } else if y + 4 * cell > hi {
                    u
                } else if y < slate_y {
                    dp
                } else {
                    r
                };
            }
        }
        // Continents: bare rock lies in tilted beds, so a tall face reads in layers instead of upright stripes.
        if crate::continent::on() {
            let tilt: Vec<i32> = (0..CS * CS)
                .map(|c| {
                    let x = (ox + (c % CS) as i32 * cell) as f32;
                    let z = (oz + (c / CS) as i32 * cell) as f32;
                    crate::continent::bed_tilt(plan.seed, x, z)
                })
                .collect();
            for (j, layer) in d.chunks_exact_mut(CS * CS).enumerate() {
                let y = oy + j as i32 * cell;
                if y < crate::SEA + 6 {
                    continue;
                }
                for (c, out) in layer.iter_mut().enumerate() {
                    if *out == rock[c] {
                        let (x, z) = (ox + (c % CS) as i32 * cell, oz + (c / CS) as i32 * cell);
                        *out = crate::continent::bed(plan.seed, (x, y + tilt[c], z), rock[c]);
                    }
                }
            }
        }
        if cliffs.is_some() {
            self.shape_cliffs(&mut d, pos, &cols);
        }
        for &(c_idx, y0, y1) in &hollows {
            let (i, k) = (c_idx % CS, c_idx / CS);
            for j in 0..CS {
                let y = oy + j as i32 * cell;
                if y >= y0 && y + cell - 1 <= y1 {
                    d[idx(i, j, k)] = air;
                }
            }
        }
        for lm in &near {
            let spawn = lm.kind == Kind::SpawnPlaza;
            // A cell of the spawn plaza can hold part of a shape that reaches past its centre, so
            // its cull allows one cell more.
            let reach = if spawn {
                lm.radius.max(plan.spawn.reach()) + 2.0 + cell as f32
            } else {
                lm.radius + 2.0
            };
            for k in 0..CS {
                for i in 0..CS {
                    let (x0, z0) = (ox + i as i32 * cell - lm.x, oz + k as i32 * cell - lm.z);
                    let (dx, dz) = (x0 + cell / 2, z0 + cell / 2);
                    if (dx * dx + dz * dz) as f32 > reach * reach {
                        continue;
                    }
                    for j in 0..CS {
                        let y0 = oy + j as i32 * cell - lm.ground as i32;
                        let b = if spawn {
                            if y0 > plan.spawn.height() || y0 + cell <= 0 {
                                continue;
                            }
                            landmark_cell(lm.kind, x0, y0, z0, cell, plan.seed, plan.spawn)
                        } else {
                            landmark_id(lm.kind, dx, y0 + cell / 2, dz, plan.seed, plan.spawn)
                        };
                        if let Some(b) = b {
                            d[idx(i, j, k)] = b;
                        }
                    }
                }
            }
        }
        if cell == 1 {
            add_falls(&mut d, &cols, oy);
        }
        if pos.lod > 2 {
            self.far_carpet(&mut d, pos, &cols, ox, oy, oz);
        } else {
            self.plant_trees(&mut d, pos, ox, oy, oz);
            if cell == 1 {
                self.plant_cacti(&mut d, ox, oy, oz);
                self.plant_reeds(&mut d, ox, oy, oz);
                self.plant_shrubs(&mut d, ox, oy, oz);
            }
        }
        Chunk::from_dense(&d)
    }
    /// The cliff samples round a column set, on the two finest levels of the continent layout.
    fn cliff_field(&self, pos: ChunkPos) -> Option<Arc<crate::cliffs::Field>> {
        if pos.lod > 1 || !crate::continent::on() || crate::cliffs::off() {
            return None;
        }
        let key = (pos.lod, pos.x, pos.z);
        if let Some(f) = self.cliffs.lock_cache().get(&key) {
            return f.clone();
        }
        let (ox, _, oz) = pos.origin();
        let field = crate::cliffs::Field::build(ox, oz, CS as i32 * pos.cell(), |x, z| {
            self.terrain.surface(x as f32, z as f32).h.floor() as i32
        })
        .map(Arc::new);
        let mut map = self.cliffs.lock_cache();
        if map.len() > COLUMN_CACHE_SETS {
            map.clear();
        }
        map.insert(key, field.clone());
        field
    }
    /// The cells of a column set with its cliffs shaped: overhangs, ledges and spikes added, hollows eaten out of the
    /// face and the ways under rock bridges opened.
    fn shaped_cells(&self, pos: ChunkPos) -> Arc<crate::cliffs::Cells> {
        let key = (pos.lod, pos.x, pos.z);
        if let Some(c) = self.shaped.lock_cache().get(&key) {
            return c.clone();
        }
        let cell = pos.cell();
        let (ox, _, oz) = pos.origin();
        let seed = self.terrain.plan.seed;
        let cols = self.columns(pos.lod, pos.x, pos.z);
        let field = self.cliff_field(pos);
        let base = crate::SEA.div_euclid(cell);
        let highest = cols.iter().map(|c| c.height).max().unwrap_or(0);
        let highest = highest.max(field.as_ref().map_or(0, |f| f.max));
        let mut cells = crate::cliffs::Cells::new(CS * CS, highest.div_euclid(cell) - base + 1);
        for (c_idx, c) in cols.iter().enumerate() {
            let x = ox + (c_idx % CS) as i32 * cell + cell / 2;
            let z = oz + (c_idx / CS) as i32 * cell + cell / 2;
            let ground = c.height.div_euclid(cell);
            for layer in base..=ground {
                cells.set(c_idx, layer - base, true);
            }
            // The village keeps its own ground.
            if (x as i64).pow(2) + (z as i64).pow(2) < 700 * 700 {
                continue;
            }
            let Some(ring) = field.as_ref().and_then(|f| f.ring(x, z, c.height)) else {
                continue;
            };
            // Nothing is eaten at or under water: the column's own, or a river's close by.
            let mut floor = crate::SEA + 2;
            if c.water > crate::SEA {
                floor = floor.max(c.water + 1);
            }
            if c.height - ring.foot() >= crate::cliffs::DROP {
                let near = self.terrain.surface(x as f32, z as f32).water_near;
                floor = floor.max(near + 1);
            }
            let lay = crate::cliffs::Lay::new(seed, x, z);
            // Only the heights the cliff can reach.
            let first = ring.foot().div_euclid(cell).max(base);
            let last = ring.top().max(c.height).div_euclid(cell);
            for layer in first..=last {
                let y = layer * cell + cell / 2;
                if layer > ground && layer * cell <= c.water {
                    continue;
                }
                if let Some(b) = crate::cliffs::block(seed, &ring, &lay, (x, y, z), c.height, floor)
                {
                    // Rock is only added to open air, and only ground is eaten.
                    if (b == B::Air as BlockId) == (layer <= ground) {
                        cells.set(c_idx, layer - base, layer > ground);
                    }
                }
            }
            if c.water <= crate::SEA {
                let long = crate::cliffs::stalactite(seed, x, z) / cell;
                if long > 0 {
                    cells.hang(c_idx, long);
                }
            }
        }
        for (c_idx, lo, hi) in self.hollows(pos, &cols) {
            for layer in base..=hi.div_euclid(cell) {
                if layer * cell >= lo && layer * cell + cell - 1 <= hi {
                    cells.set(c_idx, layer - base, false);
                }
            }
        }
        let cells = Arc::new(cells);
        let mut map = self.shaped.lock_cache();
        if map.len() > COLUMN_CACHE_SETS {
            map.clear();
        }
        map.insert(key, cells.clone());
        cells
    }
    /// The shaped cells of a column set without the rock that nothing holds up (`cliffs::joined`).
    fn joined_cells(&self, pos: ChunkPos) -> Arc<crate::cliffs::Cells> {
        let key = (pos.lod, pos.x, pos.z);
        if let Some(c) = self.joined.lock_cache().get(&key) {
            return c.clone();
        }
        let around: Vec<_> = (0..9)
            .map(|n| {
                self.shaped_cells(ChunkPos {
                    x: pos.x + n % 3 - 1,
                    z: pos.z + n / 3 - 1,
                    ..pos
                })
            })
            .collect();
        let cells = Arc::new(crate::cliffs::joined(
            &around,
            CS,
            (40 / pos.cell() as usize).max(2),
        ));
        let mut map = self.joined.lock_cache();
        if map.len() > COLUMN_CACHE_SETS {
            map.clear();
        }
        map.insert(key, cells.clone());
        cells
    }
    /// Gives a chunk its cliffs: rock added over the ground where the shaped cells are solid, ground eaten where
    /// they are not.
    fn shape_cliffs(&self, d: &mut [BlockId], pos: ChunkPos, cols: &[Column]) {
        let cell = pos.cell();
        let (ox, oy, oz) = pos.origin();
        let seed = self.terrain.plan.seed;
        let (water, air) = (B::Water as BlockId, B::Air as BlockId);
        let base = crate::SEA.div_euclid(cell);
        let cells = self.joined_cells(pos);
        for (c_idx, c) in cols.iter().enumerate() {
            let (i, k) = (c_idx % CS, c_idx / CS);
            let x = ox + i as i32 * cell + cell / 2;
            let z = oz + k as i32 * cell + cell / 2;
            let tilt = crate::continent::bed_tilt(seed, x as f32, z as f32);
            for j in 0..CS {
                let layer = oy.div_euclid(cell) + j as i32;
                if layer < base {
                    continue;
                }
                let slot = &mut d[idx(i, j, k)];
                if *slot == water {
                    continue;
                }
                let solid = cells.get(c_idx, layer - base);
                if layer * cell <= c.height {
                    if !solid {
                        *slot = air;
                    }
                } else if solid && *slot == air {
                    let y = layer * cell + cell / 2;
                    *slot = crate::continent::bed(seed, (x, y + tilt, z), B::Stone as BlockId);
                }
            }
        }
    }
    /// (column index, lowest air block, highest) for each column of a chunk that runs under a rock bridge with at
    /// least three blocks of rock left over it and no water in the way.
    fn hollows(&self, pos: ChunkPos, cols: &[Column]) -> Vec<(usize, i32, i32)> {
        if pos.lod > 1 || !crate::continent::on() {
            return Vec::new();
        }
        let cell = pos.cell();
        let (ox, _, oz) = pos.origin();
        let seed = self.terrain.plan.seed;
        let mut out = Vec::new();
        for (c_idx, c) in cols.iter().enumerate() {
            let (i, k) = ((c_idx % CS) as i32, (c_idx / CS) as i32);
            let (x, z) = (ox + i * cell + cell / 2, oz + k * cell + cell / 2);
            if let Some((lo, hi)) = crate::continent::underpass(seed, x as f32, z as f32) {
                if c.height > hi + 3
                    && c.water < lo
                    && self.terrain.surface(x as f32, z as f32).water_near < lo
                {
                    out.push((c_idx, lo, hi));
                }
            }
        }
        out
    }
    /// True when every fine column under the cell that holds (x, z) is above the water. Cells are
    /// aligned to the level's grid, so each level asks the same question about the same ground.
    fn cell_is_dry(&self, x: i32, z: i32, cell: i32) -> bool {
        let (x0, z0) = (x.div_euclid(cell) * cell, z.div_euclid(cell) * cell);
        if !dry_memo_on() {
            return self.cell_is_dry_exact(x0, z0, cell);
        }
        // The same cell is asked for by every column under it, and a far cell has cell² surface reads. The answer
        // is a pure function of the seed and the cell, so the memo cannot change it.
        let key = (x0, z0, cell, self.terrain.plan.seed);
        if let Some(v) = DRY_CELLS.with(|m| m.borrow().get(&key).copied()) {
            return v;
        }
        let v = self.cell_is_dry_exact(x0, z0, cell);
        DRY_CELLS.with(|m| {
            let mut m = m.borrow_mut();
            if m.len() >= DRY_MEMO_MAX {
                m.clear();
            }
            m.insert(key, v);
        });
        v
    }

    /// `cell_is_dry` for an aligned cell, computed from the terrain.
    fn cell_is_dry_exact(&self, x0: i32, z0: i32, cell: i32) -> bool {
        // Only the ground height is needed. A column's height is the floor of `terrain.height` at its
        // position, so this answers exactly as the full column did, without building biome and colour.
        (0..cell).all(|a| {
            (0..cell).all(|b| {
                let s = self.terrain.surface((x0 + a) as f32, (z0 + b) as f32);
                s.h.floor() as i32 >= s.water
            })
        })
    }

    /// The exact ground under a tree candidate, cached. Trees are only planted at levels 0 to 2, so
    /// their base height matches block for block across those levels.
    fn tree_column(&self, x: i32, z: i32) -> Column {
        // The shard depends only on the position, so a cell always lives in the same shard.
        let h = (x as u32).wrapping_mul(0x9E37_79B1) ^ (z as u32).wrapping_mul(0x85EB_CA77);
        let shard = &self.tree_cols[(h >> 28) as usize % TREE_SHARDS];
        if let Some(c) = shard.lock_cache().get(&(x, z)) {
            return *c;
        }
        let c = self.terrain.tree_ground(x, z);
        let mut map = shard.lock_cache();
        // Each shard holds its share of the whole cache's cap.
        if map.len() >= TREE_CACHE_CELLS / TREE_SHARDS {
            map.clear();
        }
        map.insert((x, z), c);
        c
    }

    /// Levels 3 and up are too coarse for single trees and too many to plant one by one. Each forest
    /// column is drawn as a short stack of its species' main leaf instead, so the far forest keeps its colour.
    fn far_carpet(
        &self,
        d: &mut [BlockId],
        pos: ChunkPos,
        cols: &[Column],
        ox: i32,
        oy: i32,
        oz: i32,
    ) {
        let cell = pos.cell();
        let seed = self.terrain.plan.seed;
        let tall = (8 / cell).max(1);
        for k in 0..CS {
            for i in 0..CS {
                let c = &cols[i + k * CS];
                let (x, z) = (ox + i as i32 * cell, oz + k as i32 * cell);
                // The cheap tests come first. `cell_is_dry` samples cell * cell heights, so on a beach
                // it is only asked for the few columns that could hold a tree at all. Every test is a
                // pure function of (seed, x, z), so the order changes the time and never the answer.
                if c.height <= c.water
                    || rand(seed ^ salt::FAR_TREE_ROLL, x, z) >= c.tree_density * 0.7
                    || self
                        .terrain
                        .plan
                        .landmarks
                        .iter()
                        .any(|l| !l.tree_allowed(x, z, rand(seed ^ salt::LANDMARK_TREE_ROLL, x, z)))
                {
                    continue;
                }
                if c.biome == Biome::Beach && !self.cell_is_dry(x, z, cell) {
                    continue;
                }
                let far_species = tree::choose(
                    c.biome,
                    c.height,
                    rand(
                        seed ^ salt::FAR_LEAF,
                        ox + i as i32 * cell,
                        oz + k as i32 * cell,
                    ),
                );
                let leaf = far_species.far_leaf(c.biome);
                for j in 0..CS {
                    let y = oy + j as i32 * cell;
                    if y > c.height && y <= c.height + tall * cell {
                        d[idx(i, j, k)] = far_species.leaf_id(leaf);
                    }
                }
            }
        }
    }

    /// Whether any tree candidate within `MAX_REACH` of the footprint could reach height `oy`. Conservative: it
    /// skips only what `plant_trees` would skip by density and height, so a `true` just means the full build runs.
    fn tree_reaches(&self, ox: i32, oy: i32, oz: i32, span: i32) -> bool {
        const G: i32 = TREE_GRID;
        let seed = self.terrain.plan.seed;
        for gz in (oz - MAX_REACH).div_euclid(G)..=(oz + span + MAX_REACH).div_euclid(G) {
            for gx in (ox - MAX_REACH).div_euclid(G)..=(ox + span + MAX_REACH).div_euclid(G) {
                let r = rand(seed ^ salt::TREE_CELL_ROLL, gx, gz);
                if r >= MAX_TREE_DENSITY {
                    continue;
                }
                let (tx, tz) = (
                    gx * G + (rand(seed ^ salt::TREE_CELL_X, gx, gz) * G as f32) as i32,
                    gz * G + (rand(seed ^ salt::TREE_CELL_Z, gx, gz) * G as f32) as i32,
                );
                let c = self.tree_column(tx, tz);
                if r < c.tree_density && c.height + MAX_HEIGHT >= oy {
                    return true;
                }
            }
        }
        false
    }
    /// Desert cacti (`cactus`), level 0 only. Like trees they fill air and nothing else, so ground, paving and landmark
    /// blocks are never carved or covered, and a cactus that crosses a chunk edge comes out the same from both sides.
    fn plant_cacti(&self, d: &mut [BlockId], ox: i32, oy: i32, oz: i32) {
        let id = crate::cactus::block_id();
        crate::cactus::plant(
            &self.terrain.plan,
            (ox, oz),
            CS as i32,
            &|x, z| self.tree_column(x, z),
            &mut |x, y, z| {
                if let Some(a) = in_chunk(x - ox, y - oy, z - oz) {
                    if d[a] == 0 {
                        d[a] = id;
                    }
                }
            },
        );
    }
    /// Forest-floor shrubs (`shrubs`), level 0 only, filling air and nothing else, like reeds.
    fn plant_shrubs(&self, d: &mut [BlockId], ox: i32, oy: i32, oz: i32) {
        crate::shrubs::plant(
            &self.terrain.plan,
            (ox, oz),
            CS as i32,
            &|x, z| self.tree_column(x, z),
            &mut |x, y, z, id| {
                if let Some(a) = in_chunk(x - ox, y - oy, z - oz) {
                    if d[a] == 0 {
                        d[a] = id;
                    }
                }
            },
        );
    }
    /// Shore reeds (`reeds`), level 0 only, filling air and nothing else, like cacti.
    fn plant_reeds(&self, d: &mut [BlockId], ox: i32, oy: i32, oz: i32) {
        let id = crate::reeds::block_id();
        crate::reeds::plant(
            &self.terrain.plan,
            (ox, oz),
            CS as i32,
            &|x, z| self.tree_column(x, z),
            &mut |x, y, z| {
                if let Some(a) = in_chunk(x - ox, y - oy, z - oz) {
                    if d[a] == 0 {
                        d[a] = id;
                    }
                }
            },
        );
    }
    /// One possible tree per 7x7 cell of ground. Position, species and shape all come from the cell's
    /// hash, so a tree that straddles two chunks comes out identical from both sides.
    /// `tree::grow_axes`, remembering the blocks of the trees grown last. The same blocks in the same order.
    fn grow_tree(&self, tree: &Tree, put: &mut dyn FnMut(i32, i32, i32, B, Axis)) {
        if !tree_memo_on() {
            return tree::grow_axes(tree, put);
        }
        let known = self.grown.lock_cache().get(tree).cloned();
        let cells = known.unwrap_or_else(|| {
            let mut cells = Vec::new();
            tree::grow_axes(tree, &mut |x, y, z, b, axis| {
                let (dx, dy, dz) = (x - tree.x, y - tree.base, z - tree.z);
                debug_assert!([dx, dy, dz].iter().all(|&v| i32::from(v as i8) == v));
                cells.push((dx as i8, dy as i8, dz as i8, b, axis));
            });
            let cells: Arc<[TreeCell]> = cells.into();
            let mut map = self.grown.lock_cache();
            if map.len() >= GROWN_MAX {
                map.clear();
            }
            map.insert(*tree, cells.clone());
            cells
        });
        for &(dx, dy, dz, b, axis) in cells.iter() {
            put(
                tree.x + i32::from(dx),
                tree.base + i32::from(dy),
                tree.z + i32::from(dz),
                b,
                axis,
            );
        }
    }

    /// At level 0 the trees are placed block for block. At a coarser level the same trees are drawn
    /// into the coarse cells they cover, so a far forest has the silhouette of the near one.
    fn plant_trees(&self, d: &mut [BlockId], pos: ChunkPos, ox: i32, oy: i32, oz: i32) {
        const G: i32 = TREE_GRID;
        let cell = pos.cell();
        let span = CS as i32 * cell;
        let plan = &self.terrain.plan;
        let seed = plan.seed;
        // Coarse cells of this chunk, filled by trees. Merged into the air of `d` at the end.
        let mut over = vec![B::Air; CS3];
        // The species wood id of each coarse cell that holds wood (0 elsewhere): the cell keeps its own tree's log colour.
        let mut over_wood = vec![0 as BlockId; CS3];
        // The own leaf block of the species whose leaf holds the coarse cell, when it has one (0 otherwise).
        let mut over_leaf = vec![0 as BlockId; CS3];
        // Leaf blocks that fall in each coarse cell, so a cell the canopy only grazes can be left empty (see below).
        let mut leaf_hits = vec![0u16; CS3];
        for gz in (oz - MAX_REACH).div_euclid(G)..=(oz + span + MAX_REACH).div_euclid(G) {
            for gx in (ox - MAX_REACH).div_euclid(G)..=(ox + span + MAX_REACH).div_euclid(G) {
                let (tx, tz) = (
                    gx * G + (rand(seed ^ salt::TREE_CELL_X, gx, gz) * G as f32) as i32,
                    gz * G + (rand(seed ^ salt::TREE_CELL_Z, gx, gz) * G as f32) as i32,
                );
                // No column is denser than MAX_TREE_DENSITY, so a higher roll can never plant. Skip it before looking up the column.
                let r = rand(seed ^ salt::TREE_CELL_ROLL, gx, gz);
                if r >= MAX_TREE_DENSITY {
                    continue;
                }
                let c = self.tree_column(tx, tz);
                if r >= c.tree_density
                    || (c.biome != Biome::Beach && c.height <= c.water + 2)
                    || (c.biome == Biome::Beach && c.height < c.water)
                    || c.height + MAX_HEIGHT < oy
                    || c.height > oy + span
                {
                    continue;
                }
                let keep_roll = rand(seed ^ salt::TREE_KEEP, gx, gz);
                if plan
                    .landmarks
                    .iter()
                    .any(|l| !l.tree_allowed(tx, tz, keep_roll))
                {
                    continue;
                }
                let mut species =
                    tree::choose(c.biome, c.height, rand(seed ^ salt::TREE_SPECIES, gx, gz));
                let full_species = species;
                // Thin ground (a wood's rim, a sparse grove) grows bushes and saplings among the full trees.
                // Only broadleaf trees are swapped; spruce, palms and willows keep their shape.
                if matches!(
                    species,
                    tree::Species::Oak
                        | tree::Species::Birch
                        | tree::Species::Maple
                        | tree::Species::Acacia
                        | tree::Species::Cherry
                ) && rand(seed ^ salt::TREE_SMALL, gx, gz) < tree::small_share(c.tree_density)
                {
                    species = tree::small_species(rand(seed ^ salt::TREE_SMALL_KIND, gx, gz));
                }
                // A palm stands on dry sand. Its fronds that would reach over the water are dropped below.
                if species == tree::Species::Palm && c.height < c.water {
                    continue;
                }
                let tree = Tree {
                    leaf_of: (species != full_species).then_some(full_species),
                    species,
                    x: tx,
                    base: c.height,
                    z: tz,
                    biome: c.biome,
                    snowy: c.biome == Biome::Snow,
                    seed: seed ^ salt::TREE_SUBSEED,
                };
                self.grow_tree(&tree, &mut |x: i32, y: i32, z: i32, b: B, axis: Axis| {
                    // A palm block whose cell reaches the water is dropped, so no palm touches the sea.
                    if tree.species == tree::Species::Palm && !self.cell_is_dry(x, z, cell) {
                        return;
                    }
                    // The cell (at level 0 the block itself) under this block, inside this chunk.
                    let Some(a) = in_chunk(
                        (x - ox).div_euclid(cell),
                        (y - oy).div_euclid(cell),
                        (z - oz).div_euclid(cell),
                    ) else {
                        return;
                    };
                    if cell > 1 && !tree::is_wood(b) {
                        leaf_hits[a] = leaf_hits[a].saturating_add(1);
                    }
                    if cell == 1 {
                        if d[a] == 0 || tree::is_wood(b) {
                            d[a] = if tree::is_wood(b) {
                                tree.species.wood_id_along(axis)
                            } else {
                                tree.leaf_species().leaf_id(b)
                            };
                        }
                    } else if over[a] == B::Air || (!tree::is_wood(b) && tree::is_wood(over[a])) {
                        // Coarse cell under this block. A leaf takes a cell over the wood in it, so a trunk
                        // stays hidden inside its canopy at every level; wood shows only where no leaf reaches.
                        over[a] = b;
                        over_wood[a] = if tree::is_wood(b) {
                            tree.species.wood_id()
                        } else {
                            0
                        };
                        over_leaf[a] = if !tree::is_wood(b) && tree.leaf_species().has_own_leaves()
                        {
                            tree.leaf_species().leaf_id(b)
                        } else {
                            0
                        };
                    }
                });
            }
        }
        if cell > 2 {
            // A coarse cell takes a tree's leaf if any block of it lands there, so a canopy used to swell by up to a
            // cell on every side: big cubes that hid the ground behind them. From level 2 up, a leaf cell now needs
            // a quarter of its blocks to be leaf. Level 1 (2-block cells) keeps every hit: it swells by one block at
            // most, and the far-level test needs every near leaf to have a cell above it. Wood is kept as it is. Every tree that reaches the cell is counted, so the result
            // depends only on the seed and the cell, never on which chunk loaded first.
            let need = ((cell * cell * cell) as u16 / COARSE_LEAF_SHARE_DIV).max(2);
            for a in 0..CS3 {
                if !tree::is_wood(over[a]) && over[a] != B::Air && leaf_hits[a] < need {
                    over[a] = B::Air;
                }
            }
        }
        if cell > 1 {
            // Wood with leaves on most of its sides is inside the canopy, so it becomes leaf. The test reads a
            // copy, so the result does not depend on the order cells are visited. Neighbours outside this chunk
            // are not counted; the rule is still deterministic per chunk.
            let snap = over.clone();
            for k in 0..CS {
                for j in 0..CS {
                    for i in 0..CS {
                        let a = idx(i, j, k);
                        if !tree::is_wood(snap[a]) {
                            continue;
                        }
                        let mut leaves = 0;
                        let mut lead = B::Air;
                        let mut lead_at = a;
                        for (di, dj, dk) in [
                            (-1, 0, 0),
                            (1, 0, 0),
                            (0, -1, 0),
                            (0, 1, 0),
                            (0, 0, -1),
                            (0, 0, 1),
                        ] {
                            let (ni, nj, nk) = (i as i32 + di, j as i32 + dj, k as i32 + dk);
                            if (0..CS as i32).contains(&ni)
                                && (0..CS as i32).contains(&nj)
                                && (0..CS as i32).contains(&nk)
                            {
                                let n = snap[idx(ni as usize, nj as usize, nk as usize)];
                                if n != B::Air && !tree::is_wood(n) {
                                    leaves += 1;
                                    if lead == B::Air {
                                        lead = n;
                                        lead_at = idx(ni as usize, nj as usize, nk as usize);
                                    }
                                }
                            }
                        }
                        // Birch is pale, so a birch cell that pokes out of the canopy edge (two leaf sides) is hidden
                        // too. Other trunks need three, so a trunk under its crown still shows.
                        let need = if snap[a] == B::Birch { 2 } else { 3 };
                        if leaves >= need {
                            over[a] = lead;
                            over_leaf[a] = over_leaf[lead_at];
                        }
                    }
                }
            }
        }
        // Tree cells only fill air: ground, paving and landmark blocks are never carved or covered.
        if cell > 1 {
            for (a, &b) in over.iter().enumerate() {
                if d[a] == 0 {
                    d[a] = if tree::is_wood(b) && over_wood[a] != 0 {
                        over_wood[a]
                    } else if over_leaf[a] != 0 && b != B::Air {
                        over_leaf[a]
                    } else {
                        tree::leaf_id(b)
                    };
                }
            }
        }
    }
}

/// The block a cell of `cell` blocks takes from a landmark: the topmost block found anywhere in the
/// cell's cube, from the corner at offset (`x0`, `y0`, `z0`). One sample per cell would miss anything
/// thinner than the cell, such as a one-block wall or the paving at most heights, so a coarse level
/// would lose the village. At level 0 the cell is one block and this is a single sample.
fn landmark_cell(
    kind: Kind,
    x0: i32,
    y0: i32,
    z0: i32,
    cell: i32,
    seed: u64,
    spawn: &dyn SpawnContent,
) -> Option<BlockId> {
    for dy in (y0..y0 + cell).rev() {
        for dz in z0..z0 + cell {
            for dx in x0..x0 + cell {
                // State blocks are small models drawn only at the finest level; a coarse cell skips them, so a lantern
                // does not hide the paving or the wall in its cell.
                let found = if cell == 1 {
                    landmark_id(kind, dx, dy, dz, seed, spawn)
                } else {
                    landmark_block(kind, dx, dy, dz, seed, spawn).map(|b| b as BlockId)
                };
                if let Some(b) = found {
                    return Some(b);
                }
            }
        }
    }
    None
}

/// `landmark_block` as a block id. The spawn plaza's content may also put down state blocks (`SpawnContent::state_block`),
/// which are ids the legacy `Block` list cannot hold, and they take the cell over the plain block.
fn landmark_id(
    kind: Kind,
    dx: i32,
    dy: i32,
    dz: i32,
    seed: u64,
    spawn: &dyn SpawnContent,
) -> Option<BlockId> {
    if matches!(kind, Kind::SpawnPlaza) {
        if let Some(id) = spawn.state_block(dx, dy, dz, seed) {
            return Some(id);
        }
    }
    landmark_block(kind, dx, dy, dz, seed, spawn).map(|b| b as BlockId)
}

/// The shape of each landmark as a function: given an offset from its centre at ground level,
/// which block is there? Works at any level of detail because it can be sampled at any spacing.
pub fn landmark_block(
    kind: Kind,
    dx: i32,
    dy: i32,
    dz: i32,
    seed: u64,
    spawn: &dyn SpawnContent,
) -> Option<B> {
    let r = ((dx * dx + dz * dz) as f32).sqrt();
    let y = dy as f32;
    let sq = dx.abs().max(dz.abs());
    let slot = |n: f32| {
        let a = (dz as f32).atan2(dx as f32) / std::f32::consts::TAU * n;
        a - a.floor()
    };
    match kind {
        Kind::SpawnPlaza => spawn.block(dx, dy, dz, seed),
        Kind::WatchTower => {
            if (1..=3).contains(&dy) && r <= 8.0 {
                return Some(B::Cobble);
            }
            if (1..=44).contains(&dy) && r <= 6.0 && r > 4.2 {
                return Some(B::Stone);
            }
            if dy == 44 && r <= 6.0 {
                return Some(B::Plank);
            }
            if (45..=46).contains(&dy) && r <= 7.0 && r > 5.2 && slot(12.0) < 0.5 {
                return Some(B::Stone);
            }
            if dy == 45 && r < 1.0 {
                return Some(B::Lantern);
            }
            None
        }
        Kind::GreatArch => {
            let rr = ((dx * dx + dy * dy) as f32).sqrt();
            if dy >= 1 && dz.abs() <= 3 && (17.0..=21.0).contains(&rr) {
                Some(B::Marble)
            } else {
                None
            }
        }
        Kind::ElderTree => {
            if (1..=3).contains(&dy) && r <= 7.0 - y {
                return Some(B::Trunk);
            }
            if (1..=46).contains(&dy) && r <= 4.0 - y * 0.03 {
                return Some(B::Trunk);
            }
            if (r / 22.0).powi(2) + ((y - 52.0) / 14.0).powi(2) <= 1.0 {
                return Some(
                    if rand(seed ^ salt::LANDMARK_SCATTER, dx + dy * 5, dz - dy * 3) < 0.3 {
                        B::LightLeaf
                    } else {
                        B::Leaf
                    },
                );
            }
            None
        }
        Kind::StoneRing => {
            if (1..=2).contains(&dy) && r < 3.0 {
                return Some(B::Marble);
            }
            if (r - 18.0).abs() <= 1.6 {
                if (1..=9).contains(&dy) && slot(10.0) < 0.32 {
                    return Some(B::DarkStone);
                }
                if (10..=11).contains(&dy) {
                    return Some(B::Stone);
                }
            }
            None
        }
        Kind::Ziggurat => {
            if (1..=32).contains(&dy) && sq <= 36 - ((dy - 1) / 4) * 4 {
                return Some(if (dy - 1) % 4 == 3 {
                    B::Marble
                } else {
                    B::Sand
                });
            }
            if (33..=36).contains(&dy) && sq <= 2 {
                return Some(if dy == 36 { B::Lantern } else { B::Marble });
            }
            None
        }
        Kind::Lighthouse => {
            if (1..=50).contains(&dy) && r <= 5.5 - y * 0.04 {
                return Some(if (dy / 8) % 2 == 0 {
                    B::Marble
                } else {
                    B::Cobble
                });
            }
            // The lamp room: a glass cage round one lantern that stands on the tower's top course.
            if (51..=54).contains(&dy) && r <= 2.5 {
                if dy == 51 && r < 1.0 {
                    return Some(B::Lantern);
                }
                return (r > 1.6).then_some(B::Glass);
            }
            if dy == 55 && r <= 4.0 {
                return Some(B::DarkStone);
            }
            None
        }
        Kind::Obelisk => {
            if (1..=2).contains(&dy) && sq <= 6 {
                return Some(B::Marble);
            }
            if (3..=60).contains(&dy) && sq <= 3 - dy / 24 {
                return Some(B::DarkStone);
            }
            if dy == 61 && sq == 0 {
                return Some(B::Lantern);
            }
            None
        }
    }
}

#[cfg(test)]
mod lock_tests {
    use super::*;

    #[test]
    fn a_cache_lock_poisoned_by_a_panic_is_still_usable() {
        let m = Arc::new(Mutex::new(7));
        let held = m.clone();
        let _ = std::thread::spawn(move || {
            let _g = held.lock().unwrap();
            panic!("a worker panics while it holds the cache");
        })
        .join();
        assert!(m.is_poisoned());
        assert_eq!(*m.lock_cache(), 7);
    }
}

/// The height a fine column of a surface contributes to a coarse mean: its floor, plus one on a trail's half-step
/// column (see `Terrain::column_full`), so a coarse cell over a trail agrees with the fine columns under it.
fn step_height(s: Surface) -> f32 {
    let fl = s.h.floor();
    fl + if s.path_step { 1.0 } else { 0.0 }
}

#[cfg(test)]
mod ring_cache_tests {
    use super::*;

    /// A set built after its neighbours, with the ring read from their cached surfaces, equals the same set sampled
    /// fresh. Checked at levels 0 to 2, round a coast (seed 7 spawn) and inland.
    #[test]
    fn ring_samples_from_neighbours_match_fresh_samples() {
        for seed in [7u64, 2026] {
            let plan = Arc::new(WorldPlan::new(seed));
            for lod in 0..=2u8 {
                for (cx, cz) in [(0, 0), (3, -2)] {
                    let fresh = Generator {
                        ring_from_cache: false,
                        ..Generator::new(plan.clone())
                    };
                    let cached = Generator {
                        ring_from_cache: true,
                        ..Generator::new(plan.clone())
                    };
                    for dz in -1..=1 {
                        for dx in -1..=1 {
                            if (dx, dz) != (0, 0) {
                                cached.columns(lod, cx + dx, cz + dz);
                            }
                        }
                    }
                    assert_eq!(cached.surfaces.lock_cache().len(), 8);
                    assert_eq!(
                        *cached.columns(lod, cx, cz),
                        *fresh.columns(lod, cx, cz),
                        "seed {seed} level {lod} set {cx},{cz}"
                    );
                }
            }
        }
    }
}

/// A chunk of an authored world: each cell takes the block at its lowest corner. All air stays a uniform chunk.
fn authored_chunk(f: &BlockFn, pos: ChunkPos) -> Chunk {
    let cell = pos.cell();
    let (ox, oy, oz) = pos.origin();
    let air = B::Air as BlockId;
    let mut cells = vec![air; CS * CS * CS];
    let mut col = [air; CS];
    for z in 0..CS {
        for x in 0..CS {
            col.fill(air);
            f(
                ox + x as i32 * cell,
                oz + z as i32 * cell,
                oy,
                cell,
                &mut col,
            );
            for (y, &b) in col.iter().enumerate() {
                cells[crate::chunk::idx(x, y, z)] = b;
            }
        }
    }
    Chunk::from_dense(&cells)
}
