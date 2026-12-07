//! Turns the world plan into blocks, one chunk at a time, at any level of detail.
//! A chunk never looks at another chunk, so chunks can be generated in any order or in parallel.
use crate::{
    block::Block as B,
    chunk::{idx, Chunk},
    content::SpawnContent,
    noise::rand,
    plan::{Kind, Landmark, WorldPlan},
    salt,
    terrain::{Biome, Column, Terrain, MAX_TREE_DENSITY},
    tree::{self, Tree, MAX_HEIGHT, MAX_REACH},
    ChunkPos, CS, CS3, SEA,
};
use std::{
    collections::HashMap,
    sync::{Arc, Mutex, MutexGuard},
};

/// Column sets by (lod, chunk x, chunk z). Each set is the 32x32 columns under one chunk footprint.
type ColumnMap = HashMap<(u8, i32, i32), Arc<Vec<Column>>>;
/// Tree-candidate columns by block (x, z). Chunks stacked above one another ask for the same cells.
const TREE_CACHE_CELLS: usize = 1 << 16;
/// The tree cache is split into this many locks, so threads that plant trees at once do not queue on one.
const TREE_SHARDS: usize = 16;
/// The view needs about 845 column sets (13x13 per level, 5 levels). 2048 holds it with room to move, about 24 MB at the cap.
const COLUMN_CACHE_SETS: usize = 2048;
/// The lowest whole-block ground in the 3x3 window of `hs` centred on (`i`, `k`). `hs` is the padded
/// grid of ground heights (row length `n`), so the window is always inside it.
fn window_low(hs: &[(f32, bool)], n: usize, i: usize, k: usize) -> i32 {
    let mut low = i32::MAX;
    for b in k - 1..=k + 1 {
        for a in i - 1..=i + 1 {
            low = low.min(hs[a + b * n].0.floor() as i32);
        }
    }
    low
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

pub struct Generator {
    pub terrain: Terrain,
    columns: Mutex<ColumnMap>,
    /// Exact ground under tree candidates, split across `TREE_SHARDS` locks by position (see `tree_column`).
    tree_cols: [Mutex<HashMap<(i32, i32), Column>>; TREE_SHARDS],
}
impl Generator {
    pub fn new(plan: Arc<WorldPlan>) -> Self {
        Self {
            terrain: Terrain { plan },
            columns: Mutex::new(HashMap::new()),
            tree_cols: std::array::from_fn(|_| Mutex::new(HashMap::new())),
        }
    }
    /// The 32x32 columns under a chunk. Shared by every chunk stacked above the same ground.
    pub fn columns(&self, lod: u8, cx: i32, cz: i32) -> Arc<Vec<Column>> {
        if let Some(c) = self.columns.lock_cache().get(&(lod, cx, cz)) {
            return c.clone();
        }
        let cell = 1i32 << lod;
        let (ox, oz) = (cx * CS as i32 * cell, cz * CS as i32 * cell);
        let n = CS + 2;
        let mut hs = vec![(0f32, false); n * n];
        for k in 0..n {
            for i in 0..n {
                hs[i + k * n] = self.terrain.height(
                    (ox + (i as i32 - 1) * cell + cell / 2) as f32,
                    (oz + (k as i32 - 1) * cell + cell / 2) as f32,
                );
            }
        }
        let mut cols = Vec::with_capacity(CS * CS);
        for k in 1..=CS {
            for i in 1..=CS {
                let (h, trail) = hs[i + k * n];
                let d = |a: usize| (hs[a].0 - h).abs();
                let slope = (d(i - 1 + k * n)
                    .max(d(i + 1 + k * n))
                    .max(d(i + (k - 1) * n))
                    .max(d(i + (k + 1) * n))
                    / cell as f32)
                    .round() as i32;
                cols.push(self.terrain.column_with(
                    ox + (i as i32 - 1) * cell + cell / 2,
                    oz + (k as i32 - 1) * cell + cell / 2,
                    h,
                    trail,
                    slope,
                ));
            }
        }
        // A coarse cell is water when any fine column under it is under water, so each column keeps the
        // lowest fine ground under it. Level 1 samples its four fine columns exactly, since its ring
        // boundary is the one that shows. Levels 2 and up reuse the centre heights already computed for
        // the 3x3 block of columns around each one, which is cheap but approximate. Level 0 keeps its
        // height. Everything here depends only on the column's position, so it is the same whichever
        // chunk asks.
        if cell == 2 {
            // Level 1's top is the mean of its four fine heights, not the centre sample. A centre sample rounds
            // on its own, so flat ground at a ring edge sat a block off the fine columns beside it. The mean
            // lands on the fine tops more often (tests/lod_match.rs: total mismatch down about a fifth).
            for k in 1..=CS {
                for i in 1..=CS {
                    let col = (i - 1) + (k - 1) * CS;
                    let (x0, z0) = (ox + (i as i32 - 1) * cell, oz + (k as i32 - 1) * cell);
                    let (centre, _) = hs[i + k * n];
                    let mut sum = centre;
                    for (a, b) in [(0, 0), (1, 0), (0, 1)] {
                        sum += self.terrain.height((x0 + a) as f32, (z0 + b) as f32).0;
                    }
                    cols[col].height = (sum / 4.0).floor() as i32;
                }
            }
            // Only ground near the water line can change whether a level-1 cell is water, so the four
            // exact samples are taken only there. Well above or below the water line the 3x3 centre
            // window already decides it, and that costs no extra height calls.
            const NEAR_SEA: i32 = 12;
            for k in 1..=CS {
                for i in 1..=CS {
                    let near = window_low(&hs, n, i, k);
                    let col = (i - 1) + (k - 1) * CS;
                    if !(SEA - NEAR_SEA..=SEA + NEAR_SEA).contains(&near) {
                        cols[col].low = near;
                        continue;
                    }
                    // The centre sample is the fine column at (1, 1) of this cell, so only the other
                    // three fine columns need a height call.
                    let (x0, z0) = (ox + (i as i32 - 1) * cell, oz + (k as i32 - 1) * cell);
                    let mut low = hs[i + k * n].0.floor() as i32;
                    for (a, b) in [(0, 0), (1, 0), (0, 1)] {
                        let (hf, _) = self.terrain.height((x0 + a) as f32, (z0 + b) as f32);
                        low = low.min(hf.floor() as i32);
                    }
                    cols[col].low = low;
                }
            }
        } else if cell > 2 {
            for k in 1..=CS {
                for i in 1..=CS {
                    cols[(i - 1) + (k - 1) * CS].low = window_low(&hs, n, i, k);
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
    /// Whether the column set under chunk footprint (`lod`, `cx`, `cz`) is already in memory.
    pub fn has_columns(&self, lod: u8, cx: i32, cz: i32) -> bool {
        self.columns.lock_cache().contains_key(&(lod, cx, cz))
    }
    /// Puts a column set that was computed earlier (the disk cache has it) in memory, as `columns` would.
    pub fn insert_columns(&self, lod: u8, cx: i32, cz: i32, cols: Vec<Column>) {
        self.put_columns(lod, cx, cz, Arc::new(cols));
    }
    pub fn generate(&self, pos: ChunkPos) -> Chunk {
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
        let (lo, hi) = cols.iter().fold((i32::MAX, i32::MIN), |(a, b), c| {
            (a.min(c.low), b.max(c.height))
        });
        let near: Vec<&Landmark> = plan
            .landmarks
            .iter()
            .filter(|l| {
                let r = l.radius as i32 + 2;
                l.x + r >= ox
                    && l.x - r < ox + span
                    && l.z + r >= oz
                    && l.z - r < oz + span
                    && oy < l.ground as i32 + 80
                    && oy + span > l.ground as i32 - 2
            })
            .collect();
        if exits && near.is_empty() {
            // cheap exits: all sky, or all deep rock
            if oy > hi.max(SEA) + 16 {
                return Chunk::uniform(B::Air as u8);
            }
            if oy + span < lo - 4 * cell {
                return Chunk::uniform(B::Stone as u8);
            }
        }
        // Filled one layer (one height `j`) at a time, so each layer is a contiguous run of the buffer and the
        // column index `i + k * CS` runs along it. Every block depends only on its column and its height, so
        // the order of writes does not change the result. The per-column values are split into flat arrays
        // first, so the inner loop is plain selects over arrays and can run as SIMD.
        let mut low = [0i32; CS * CS];
        let mut top = [0u8; CS * CS];
        let mut under = [0u8; CS * CS];
        let mut height = [0i32; CS * CS];
        for (c_idx, c) in cols.iter().enumerate() {
            low[c_idx] = c.low;
            height[c_idx] = c.height;
            top[c_idx] = c.top as u8;
            under[c_idx] = match c.top {
                B::Sand => B::Sand,
                B::Stone | B::DarkStone => c.top,
                _ => B::Dirt,
            } as u8;
        }
        let (water, air, stone) = (B::Water as u8, B::Air as u8, B::Stone as u8);
        let mut d = vec![0u8; CS3];
        for (j, layer) in d.chunks_exact_mut(CS * CS).enumerate() {
            let y = oy + j as i32 * cell;
            let columns = layer.iter_mut().zip(low.iter()).zip(height.iter());
            for (((out, &lo), &hi), (&t, &u)) in columns.zip(top.iter().zip(under.iter())) {
                *out = if y <= SEA && y + cell - 1 > lo {
                    water
                } else if y > hi {
                    air
                } else if y + cell > hi {
                    t
                } else if y + 4 * cell > hi {
                    u
                } else {
                    stone
                };
            }
        }
        for lm in &near {
            let spawn = lm.kind == Kind::SpawnPlaza;
            // A cell of the spawn plaza can hold part of a shape that reaches past its centre, so
            // its cull allows one cell more.
            let reach = lm.radius + 2.0 + if spawn { cell as f32 } else { 0.0 };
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
                            landmark_block(lm.kind, dx, y0 + cell / 2, dz, plan.seed, plan.spawn)
                        };
                        if let Some(b) = b {
                            d[idx(i, j, k)] = b as u8;
                        }
                    }
                }
            }
        }
        if pos.lod > 2 {
            self.far_carpet(&mut d, pos, &cols, ox, oy, oz);
        } else {
            self.plant_trees(&mut d, pos, ox, oy, oz);
        }
        Chunk::from_dense(&d)
    }
    /// True when every fine column under the cell that holds (x, z) is above the water. Cells are
    /// aligned to the level's grid, so each level asks the same question about the same ground.
    fn cell_is_dry(&self, x: i32, z: i32, cell: i32) -> bool {
        let (x0, z0) = (x.div_euclid(cell) * cell, z.div_euclid(cell) * cell);
        // Only the ground height is needed. A column's height is the floor of `terrain.height` at its
        // position, so this answers exactly as the full column did, without building biome and colour.
        (0..cell).all(|a| {
            (0..cell).all(|b| {
                let h = self.terrain.height((x0 + a) as f32, (z0 + b) as f32).0;
                h.floor() as i32 >= SEA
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
        let c = self.terrain.column(x, z, 0);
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
    fn far_carpet(&self, d: &mut [u8], pos: ChunkPos, cols: &[Column], ox: i32, oy: i32, oz: i32) {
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
                if c.height <= SEA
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
                let leaf = tree::choose(
                    c.biome,
                    c.height,
                    rand(
                        seed ^ salt::FAR_LEAF,
                        ox + i as i32 * cell,
                        oz + k as i32 * cell,
                    ),
                )
                .far_leaf(c.biome);
                for j in 0..CS {
                    let y = oy + j as i32 * cell;
                    if y > c.height && y <= c.height + tall * cell {
                        d[idx(i, j, k)] = leaf as u8;
                    }
                }
            }
        }
    }

    /// One possible tree per 7x7 cell of ground. Position, species and shape all come from the cell's
    /// hash, so a tree that straddles two chunks comes out identical from both sides.
    /// At level 0 the trees are placed block for block. At a coarser level the same trees are drawn
    /// into the coarse cells they cover, so a far forest has the silhouette of the near one.
    fn plant_trees(&self, d: &mut [u8], pos: ChunkPos, ox: i32, oy: i32, oz: i32) {
        const G: i32 = 7;
        let cell = pos.cell();
        let span = CS as i32 * cell;
        let plan = &self.terrain.plan;
        let seed = plan.seed;
        // Coarse cells of this chunk, filled by trees. Merged into the air of `d` at the end.
        let mut over = vec![B::Air; CS3];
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
                    || (c.biome != Biome::Beach && c.height <= SEA + 2)
                    || (c.biome == Biome::Beach && c.height < SEA)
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
                // Thin ground (a wood's rim, a sparse grove) grows bushes and saplings among the full trees.
                // Only broadleaf trees are swapped; spruce, palms and willows keep their shape.
                if matches!(
                    species,
                    tree::Species::Oak
                        | tree::Species::Birch
                        | tree::Species::Maple
                        | tree::Species::Acacia
                ) && rand(seed ^ salt::TREE_SMALL, gx, gz) < tree::small_share(c.tree_density)
                {
                    species = tree::small_species(rand(seed ^ salt::TREE_SMALL_KIND, gx, gz));
                }
                // A palm stands on dry sand. Its fronds that would reach over the water are dropped below.
                if species == tree::Species::Palm && c.height < SEA {
                    continue;
                }
                let tree = Tree {
                    species,
                    x: tx,
                    base: c.height,
                    z: tz,
                    biome: c.biome,
                    snowy: c.biome == Biome::Snow,
                    seed: seed ^ salt::TREE_SUBSEED,
                };
                tree::grow(&tree, &mut |x: i32, y: i32, z: i32, b: B| {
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
                    if cell == 1 {
                        if d[a] == 0 || tree::is_wood(b) {
                            d[a] = b as u8;
                        }
                    } else if over[a] == B::Air || (!tree::is_wood(b) && tree::is_wood(over[a])) {
                        // Coarse cell under this block. A leaf takes a cell over the wood in it, so a trunk
                        // stays hidden inside its canopy at every level; wood shows only where no leaf reaches.
                        over[a] = b;
                    }
                });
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
                                    }
                                }
                            }
                        }
                        // Birch is pale, so a birch cell that pokes out of the canopy edge (two leaf sides) is hidden
                        // too. Other trunks need three, so a trunk under its crown still shows.
                        let need = if snap[a] == B::Birch { 2 } else { 3 };
                        if leaves >= need {
                            over[a] = lead;
                        }
                    }
                }
            }
        }
        // Tree cells only fill air: ground, paving and landmark blocks are never carved or covered.
        if cell > 1 {
            for (a, &b) in over.iter().enumerate() {
                if d[a] == 0 {
                    d[a] = b as u8;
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
) -> Option<B> {
    for dy in (y0..y0 + cell).rev() {
        for dz in z0..z0 + cell {
            for dx in x0..x0 + cell {
                if let Some(b) = landmark_block(kind, dx, dy, dz, seed, spawn) {
                    return Some(b);
                }
            }
        }
    }
    None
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
            if (51..=54).contains(&dy) && r <= 2.5 {
                return Some(B::Lantern);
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
