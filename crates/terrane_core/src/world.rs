//! The world as the game sees it: ask for any chunk or block and it is loaded from disk,
//! taken from memory, or generated. Memory stays under a budget by dropping the chunks used longest ago.
use crate::block::BlockId;
use crate::{
    block::AIR,
    chunk::{idx, Chunk},
    edit::Overrides,
    gen::Generator,
    gencache::{self, GenCache},
    mesh::{mesh_padded_blend, mesh_padded_opts, pidx, Mesh, P},
    par::par_map,
    plan::WorldPlan,
    region::RegionStore,
    seabed, ChunkPos, CS,
};
use std::{
    borrow::Cow,
    collections::{HashMap, HashSet},
    sync::Arc,
};

/// The finest chunk positions a coarser chunk covers, as `lo..hi` per axis. A level-`L` chunk covers `2^L` finest
/// chunks along each axis.
fn finest_box(pos: ChunkPos) -> ([i32; 3], [i32; 3]) {
    let cell = pos.cell();
    let lo = [pos.x * cell, pos.y * cell, pos.z * cell];
    (lo, lo.map(|v| v + cell))
}

/// The edits in memory for finest chunks in `lo..hi`. A box with fewer finest positions than there are edits is
/// looked up one position at a time; otherwise every edit is checked. Both give the same edits, and the cost is the
/// smaller of the two, so a coarse chunk does not scan a large edit set when its box is small.
fn live_edits_in(
    edits: &HashMap<ChunkPos, Arc<Overrides>>,
    lo: [i32; 3],
    hi: [i32; 3],
) -> Vec<(ChunkPos, &Overrides)> {
    let volume: u64 = (0..3).map(|a| (hi[a] - lo[a]).max(0) as u64).product();
    if volume <= edits.len() as u64 {
        let mut out = Vec::new();
        for x in lo[0]..hi[0] {
            for y in lo[1]..hi[1] {
                for z in lo[2]..hi[2] {
                    let p = ChunkPos::new(0, x, y, z);
                    if let Some(o) = edits.get(&p) {
                        out.push((p, o.as_ref()));
                    }
                }
            }
        }
        return out;
    }
    edits
        .iter()
        .filter(|(p, _)| {
            let c = [p.x, p.y, p.z];
            (0..3).all(|a| c[a] >= lo[a] && c[a] < hi[a])
        })
        .map(|(p, o)| (*p, o.as_ref()))
        .collect()
}

/// Writes the edits that sit on a coarse chunk's corners over it. A coarse cell stands for the finest block at its
/// corner, the point the generator samples for that cell. So an edit shows at this level when it is on a corner, and
/// an edit off the corners shows only at the finest level. A finest voxel maps to at most one corner, so the order of
/// `sources` does not change the result. Returns true when any edit landed.
fn coarse_overlay(pos: ChunkPos, chunk: &mut Chunk, sources: &[(ChunkPos, &Overrides)]) -> bool {
    let cell = pos.cell();
    let (ox, oy, oz) = pos.origin();
    let cs = CS as i32;
    let span = cs * cell;
    let mut dense: Option<Vec<BlockId>> = None;
    for (p, ov) in sources {
        for (i, block) in ov.cells() {
            // The voxel's place in its finest chunk: `chunk::idx` is x + z * CS + y * CS * CS.
            let (lx, lz, ly) = (i % CS, (i / CS) % CS, i / (CS * CS));
            let w = [
                p.x * cs + lx as i32 - ox,
                p.y * cs + ly as i32 - oy,
                p.z * cs + lz as i32 - oz,
            ];
            // Inside this chunk, and on a corner of its grid.
            if (0..3).any(|a| w[a] < 0 || w[a] >= span || w[a] % cell != 0) {
                continue;
            }
            let c = w.map(|v| (v / cell) as usize);
            let d = dense.get_or_insert_with(|| chunk.to_dense());
            d[idx(c[0], c[1], c[2])] = block;
        }
    }
    match dense {
        Some(d) => {
            *chunk = Chunk::from_dense(&d);
            true
        }
        None => false,
    }
}

#[cfg(test)]
mod coarse_tests {
    use super::*;

    /// A level-1 chunk over stone, with one edit on a corner and one off it. Only the corner edit shows.
    #[test]
    fn only_corner_edits_show_at_coarse_levels() {
        let pos = ChunkPos::new(1, 0, 0, 0); // covers finest chunk 0..2 on each axis: blocks 0..32
        let mut ov = Overrides::default();
        // Voxel (2, 4, 6) is on the corner grid of a level-1 chunk (even coordinates). It becomes air.
        ov.set(idx(2, 4, 6), 0);
        // Voxel (1, 4, 6) is off the grid. It must not show here.
        ov.set(idx(1, 4, 6), 0);
        let mut chunk = Chunk::uniform(3);
        let sources = [(ChunkPos::new(0, 0, 0, 0), &ov)];
        assert!(coarse_overlay(pos, &mut chunk, &sources));
        let dense = chunk.to_dense();
        assert_eq!(
            dense[idx(1, 2, 3)],
            0,
            "the corner edit shows, at coarse voxel (1, 2, 3)"
        );
        assert_eq!(
            dense.iter().filter(|&&b| b == 0).count(),
            1,
            "nothing else changed"
        );
    }

    /// Edits from finest chunks outside the chunk's box are not used, and a chunk with none is unchanged.
    #[test]
    fn edits_outside_the_box_are_ignored() {
        let pos = ChunkPos::new(1, 0, 0, 0);
        let mut ov = Overrides::default();
        ov.set(idx(2, 2, 2), 0);
        let mut chunk = Chunk::uniform(3);
        let outside = [(ChunkPos::new(0, 2, 0, 0), &ov)];
        assert!(!coarse_overlay(pos, &mut chunk, &outside));
        assert_eq!(chunk.to_dense(), vec![3; CS * CS * CS]);
    }

    /// The two ways of finding edits in a box give the same set: the per-position lookup for a small box, and the
    /// scan of every edit for a large one.
    #[test]
    fn lookup_and_scan_find_the_same_edits() {
        let mut edits: HashMap<ChunkPos, Arc<Overrides>> = HashMap::new();
        for x in -3..5 {
            for z in 0..4 {
                edits.insert(ChunkPos::new(0, x, 0, z), Arc::new(Overrides::default()));
            }
        }
        let keys = |lo: [i32; 3], hi: [i32; 3]| {
            let mut k: Vec<[i32; 3]> = live_edits_in(&edits, lo, hi)
                .iter()
                .map(|(p, _)| [p.x, p.y, p.z])
                .collect();
            k.sort();
            k
        };
        // Small box: 3 by 1 by 2 = 6 positions, fewer than the 32 edits, so each position is looked up.
        let small = keys([-1, 0, 0], [2, 1, 2]);
        let want: Vec<[i32; 3]> = (-1..2)
            .flat_map(|x| (0..2).map(move |z| [x, 0, z]))
            .filter(|k| edits.contains_key(&ChunkPos::new(0, k[0], k[1], k[2])))
            .collect();
        let mut want = want;
        want.sort();
        assert_eq!(small, want);
        assert_eq!(small.len(), 6);
        // Huge box: far more positions than edits, so every edit is checked.
        let all = keys([-100, -100, -100], [100, 100, 100]);
        assert_eq!(all.len(), edits.len());
        // An empty box finds nothing, either way.
        assert!(keys([2, 0, 0], [2, 1, 1]).is_empty());
    }
}

struct Slot {
    /// Shared with any `Shared` view taken from it. A chunk changed while a view holds it is copied first.
    chunk: Arc<Chunk>,
    used: u64,
}

#[derive(Default, Debug, Clone)]
pub struct Stats {
    pub generated: u64,
    /// Chunks that had player edits, which were written over their unedited chunk when loaded.
    pub loaded: u64,
    /// Chunks read from the generated-chunk cache (`gencache`) instead of generated.
    pub cached: u64,
    pub hits: u64,
    pub evicted: u64,
    /// Chunks with edits written to the saves by `flush`.
    pub saved: u64,
}

pub struct World {
    pub plan: Arc<WorldPlan>,
    /// Shared with the views (`Shared`), which mesh on other threads. Derefs to `Generator`.
    pub gen: Arc<Generator>,
    slots: HashMap<ChunkPos, Slot>,
    bytes: usize,
    pub budget: usize,
    tick: u64,
    store: Option<RegionStore>,
    gcache: Option<GenCache>,
    /// Every player edit, per level-0 chunk, as a delta over the unedited chunk. Kept whole in memory: it is
    /// small, and eviction never has to write anything. Loaded from `store` the first time a chunk is needed.
    edits: HashMap<ChunkPos, Arc<Overrides>>,
    /// Chunks whose edits changed since the last `flush`.
    edit_dirty: HashSet<ChunkPos>,
    pub stats: Stats,
    /// Keep the faces between neighbouring leaf blocks (finest ring), for see-through canopies. Costs quads.
    pub inner_leaves: bool,
    /// Blend rank per block id (see `blend`): when set, level-0 top faces get connected-ground fringes. Off in the
    /// engine by default; the game sets it unless `TERRANE_BLEND=0`.
    pub blend_rank: Option<std::sync::Arc<Vec<u8>>>,
}

/// A closed world's memory (`World::close`). Dropping it frees everything in one go.
pub struct Closed {
    chunks: Vec<Arc<Chunk>>,
    bytes: usize,
    gen: Arc<Generator>,
}

impl Closed {
    /// Bytes of chunks it holds.
    pub fn bytes(&self) -> usize {
        self.bytes
    }

    /// Frees the chunks about `step` bytes at a time, calling `pause` after each, then the generator's caches.
    pub fn free(self, step: usize, mut pause: impl FnMut()) {
        let mut freed = 0;
        for c in self.chunks {
            freed += c.bytes() + 64;
            drop(c);
            if freed >= step {
                freed = 0;
                pause();
            }
        }
        drop(self.gen);
    }
}

impl World {
    /// A world with the empty spawn plaza (see `content`). The game uses `with_plan` with its own content.
    pub fn new(seed: u64, budget_bytes: usize, store: Option<RegionStore>) -> Self {
        Self::with_plan(Arc::new(WorldPlan::new(seed)), budget_bytes, store)
    }
    /// A world over a given plan, for the game's content (`WorldPlan::with_spawn`).
    pub fn with_plan(
        plan: Arc<WorldPlan>,
        budget_bytes: usize,
        store: Option<RegionStore>,
    ) -> Self {
        Self {
            gen: Arc::new(Generator::new(plan.clone())),
            plan,
            slots: HashMap::new(),
            bytes: 0,
            budget: budget_bytes,
            tick: 0,
            store,
            gcache: None,
            edits: HashMap::new(),
            edit_dirty: HashSet::new(),
            stats: Stats::default(),
            inner_leaves: true,
            blend_rank: None,
        }
    }

    /// Sets the world border. Chunks past it are never generated, loaded from the cache, or read from the store.
    pub fn with_limit(mut self, limit: crate::bounds::Limit) -> Self {
        // The generator is shared only once the world has streamed, so this is still the only handle.
        if let Some(g) = Arc::get_mut(&mut self.gen) {
            g.limit = Some(limit);
        }
        self
    }

    /// Makes the whole world authored: every block comes from `f` (see `gen::BlockFn`), not the terrain. Edits,
    /// saves and the border work as in any world. Do not give such a world a generation cache keyed only by seed.
    pub fn with_blocks(mut self, f: crate::gen::BlockFn) -> Self {
        if let Some(g) = Arc::get_mut(&mut self.gen) {
            g.authored = Some(f);
        }
        self
    }

    /// Hands the world authored zones (`zone.rs`). Their chunks replace the terrain, are never cached, and so never
    /// reach the cache or a seed's saves.
    pub fn with_zones(mut self, zones: Vec<Arc<crate::zone::LazyZone>>) -> Self {
        if let Some(g) = Arc::get_mut(&mut self.gen) {
            g.zones = zones;
        }
        self
    }

    /// Adds the generated-chunk cache. The cache holds unedited chunks only: player edits are written over a
    /// chunk after it comes out of the cache. `None` leaves generation as it was.
    pub fn with_gen_cache(mut self, cache: Option<GenCache>) -> Self {
        self.gcache = cache;
        self
    }

    /// The generated-chunk cache, if one is attached, for its counts.
    pub fn gen_cache(&self) -> Option<&GenCache> {
        self.gcache.as_ref()
    }

    pub fn loaded(&self) -> usize {
        self.slots.len()
    }

    /// Every chunk now in memory, in no fixed order. A caller that needs an order must sort; one that only applies a
    /// per-cell rule to each chunk does not.
    pub fn loaded_positions(&self) -> Vec<ChunkPos> {
        self.slots.keys().copied().collect()
    }

    pub fn memory(&self) -> usize {
        self.bytes
    }

    /// Puts the column set under a cached chunk in the generator's memory, so the water, ground colour and
    /// seabed props of that chunk do not recompute it. A set that is not cached is left to be computed.
    fn preload_columns(&mut self, pos: ChunkPos) {
        if self.gen.has_columns(pos.lod, pos.x, pos.z) {
            return;
        }
        let Some(gc) = self.gcache.as_mut() else {
            return;
        };
        if let Some(cols) = gc.get_columns(pos.lod, pos.x, pos.z) {
            self.gen.insert_columns(pos.lod, pos.x, pos.z, cols);
        }
    }

    /// Loads the saved edits of a level-0 chunk into memory, if it has any and they are not loaded yet.
    fn load_edits_for(&mut self, pos: ChunkPos) {
        // A zone's blocks come from its author, so a world file never holds an edit there (see `flush`).
        if pos.lod != 0 || self.edits.contains_key(&pos) || self.gen.in_zone(pos) {
            return;
        }
        if let Some(ov) = self.store.as_mut().and_then(|s| s.load_edits(pos)) {
            self.edits.insert(pos, Arc::new(ov));
        }
    }

    /// Writes the player's edits over a chunk. A level-0 chunk takes its own edits. A coarser chunk takes the edits
    /// on its corners (see `coarse_overlay`). Returns true when the chunk had any.
    fn apply_edits(&mut self, pos: ChunkPos, chunk: &mut Chunk) -> bool {
        if pos.lod != 0 {
            return self.apply_coarse_edits(pos, chunk);
        }
        self.load_edits_for(pos);
        match self.edits.get(&pos) {
            Some(ov) => {
                ov.apply(chunk);
                true
            }
            None => false,
        }
    }

    /// The edits on a coarser chunk's corners: the saved ones, read from the regions the chunk covers, and the ones in
    /// memory. Where a chunk is in memory, its memory copy is the one that counts.
    fn apply_coarse_edits(&mut self, pos: ChunkPos, chunk: &mut Chunk) -> bool {
        let (lo, hi) = finest_box(pos);
        let saved = self
            .store
            .as_mut()
            .map(|s| s.load_edits_in(lo, hi))
            .unwrap_or_default();
        let mut sources = live_edits_in(&self.edits, lo, hi);
        sources.extend(
            saved
                .iter()
                .filter(|(p, _)| !self.edits.contains_key(p))
                .map(|(p, o)| (*p, o)),
        );
        coarse_overlay(pos, chunk, &sources)
    }

    fn ensure(&mut self, pos: ChunkPos) {
        self.tick += 1;
        if let Some(s) = self.slots.get_mut(&pos) {
            s.used = self.tick;
            self.stats.hits += 1;
            return;
        }
        // The unedited chunk first, from the cache or the generator. Edits are written over it after, so the
        // cache never sees an edited chunk.
        // Past the world border the chunk is air: it is not read from the cache, generated or written to it.
        let outside = self.gen.outside(pos);
        let zoned = self.gen.zone_chunk(pos).is_some();
        let cached = if outside || zoned {
            None
        } else {
            self.gcache.as_mut().and_then(|c| c.get(pos))
        };
        let mut chunk = match cached {
            Some(c) => {
                self.stats.cached += 1;
                self.preload_columns(pos);
                c
            }
            None => {
                if !outside && !zoned {
                    self.stats.generated += 1;
                }
                let c = self.gen.generate(pos);
                if let Some(gc) = self.gcache.as_mut().filter(|_| !outside && !zoned) {
                    gc.put(pos, &c);
                    let cols = self.gen.columns(pos.lod, pos.x, pos.z);
                    gc.put_columns(pos.lod, pos.x, pos.z, &cols);
                }
                c
            }
        };
        if self.apply_edits(pos, &mut chunk) {
            self.stats.loaded += 1;
        }
        self.bytes += chunk.bytes() + 64;
        self.slots.insert(
            pos,
            Slot {
                chunk: Arc::new(chunk),
                used: self.tick,
            },
        );
        if self.bytes > self.budget {
            self.evict(Some(pos));
        }
    }

    /// Drops the chunks used longest ago until memory is under three quarters of the budget. `keep` is never dropped.
    /// Shuts the world's files (what is pending for the generation cache is written first) and hands back what it holds
    /// in memory, for a caller that frees it bit by bit. Save first: `save` needs the world.
    pub fn close(self) -> Closed {
        drop((self.store, self.gcache));
        Closed {
            chunks: self.slots.into_values().map(|s| s.chunk).collect(),
            bytes: self.bytes,
            gen: self.gen,
        }
    }

    fn evict(&mut self, keep: Option<ChunkPos>) {
        let mut order: Vec<(u64, ChunkPos)> = self
            .slots
            .iter()
            .filter(|(p, _)| Some(**p) != keep)
            .map(|(p, s)| (s.used, *p))
            .collect();
        order.sort_unstable_by_key(|e| e.0);
        for (_, p) in order {
            if self.bytes <= self.budget * 3 / 4 {
                break;
            }
            let s = self.slots.remove(&p).unwrap();
            self.bytes -= s.chunk.bytes() + 64;
            self.stats.evicted += 1;
        }
    }

    pub fn chunk(&mut self, pos: ChunkPos) -> &Chunk {
        self.ensure(pos);
        &self.slots[&pos].chunk
    }

    fn locate(x: i32, y: i32, z: i32) -> (ChunkPos, usize) {
        let c = CS as i32;
        (
            ChunkPos::new(0, x.div_euclid(c), y.div_euclid(c), z.div_euclid(c)),
            idx(
                x.rem_euclid(c) as usize,
                y.rem_euclid(c) as usize,
                z.rem_euclid(c) as usize,
            ),
        )
    }

    pub fn get_block(&mut self, x: i32, y: i32, z: i32) -> BlockId {
        let (p, i) = Self::locate(x, y, z);
        self.chunk(p).get(i)
    }

    /// Change one block (a break is `block` = air). The change is kept as an edit, written to the saves on
    /// `flush`, and survives eviction and restarts.
    pub fn set_block(&mut self, x: i32, y: i32, z: i32, block: BlockId) {
        let (p, i) = Self::locate(x, y, z);
        self.ensure(p);
        let s = self.slots.get_mut(&p).unwrap();
        let before = s.chunk.bytes();
        Arc::make_mut(&mut s.chunk).set(i, block);
        self.bytes = self.bytes + s.chunk.bytes() - before;
        Arc::make_mut(self.edits.entry(p).or_default()).set(i, block);
        self.edit_dirty.insert(p);
    }

    /// Change one block without recording an edit: the cell stays "unedited", is not saved, and a later reload
    /// shows the generated block again. For blocks that regrow (see `dimension::Respawn`).
    pub fn set_block_raw(&mut self, x: i32, y: i32, z: i32, block: BlockId) {
        let (p, i) = Self::locate(x, y, z);
        self.ensure(p);
        let s = self.slots.get_mut(&p).unwrap();
        let before = s.chunk.bytes();
        Arc::make_mut(&mut s.chunk).set(i, block);
        self.bytes = self.bytes + s.chunk.bytes() - before;
    }

    /// The block the generator puts at this cell, ignoring every edit.
    pub fn generated_block(&self, x: i32, y: i32, z: i32) -> BlockId {
        let (p, i) = Self::locate(x, y, z);
        self.gen.generate(p).get(i)
    }

    /// Whether the player changed this cell (placed or broke a block there). Generated blocks that were never
    /// touched are not edited.
    pub fn is_edited(&mut self, x: i32, y: i32, z: i32) -> bool {
        let (p, i) = Self::locate(x, y, z);
        self.load_edits_for(p);
        self.edits.get(&p).is_some_and(|ov| ov.get(i).is_some())
    }

    /// Flowing water reads and writes through `set_block`, so every change is kept as an edit like any other.
    /// See `fluid.rs`.
    /// Whether the player removed the generated plant at this cell. The cell's block is not read: a plant sits in
    /// air, and the record outlives any block placed there.
    pub fn plant_removed(&mut self, x: i32, y: i32, z: i32) -> bool {
        let (p, i) = Self::locate(x, y, z);
        self.load_edits_for(p);
        self.edits.get(&p).is_some_and(|ov| ov.plant_removed(i))
    }

    /// Remove the generated plant at this cell. The record is kept as an edit, written on `flush`, and the chunk's
    /// props are meshed again without it. The block grid does not change.
    pub fn remove_plant(&mut self, x: i32, y: i32, z: i32) {
        let (p, i) = Self::locate(x, y, z);
        self.load_edits_for(p);
        Arc::make_mut(self.edits.entry(p).or_default()).remove_plant(i);
        self.edit_dirty.insert(p);
    }

    /// Whether the chunk holding `pos` is in memory now. Unlike `chunk`, this never loads or generates anything.
    pub fn is_loaded(&self, pos: ChunkPos) -> bool {
        self.slots.contains_key(&pos)
    }

    /// Highest solid block in a column, searching down from `from`.
    pub fn surface_y(&mut self, x: i32, z: i32, from: i32) -> i32 {
        let mut y = from;
        while y > 0 && self.get_block(x, y, z) == AIR {
            y -= 1;
        }
        y
    }

    /// The chunks a mesh of `pos` with these open faces reads: `pos`, and each neighbour its closed faces
    /// look at. Pass them to `prepare` before `mesh_prepared` or `chunk_shared`.
    pub fn padding_positions(pos: ChunkPos, open: [bool; 6]) -> Vec<ChunkPos> {
        let mut out = vec![pos];
        out.extend(
            (0..6)
                .filter(|&f| !open[f])
                .filter_map(|f| neighbour(pos, f)),
        );
        out
    }

    /// Makes the chunks at `positions` ready for the readers that take `&self` (`chunk_shared`,
    /// `mesh_prepared`): loads their saved edits, takes each one from the cache or generates it, and keeps it in
    /// memory. Generation runs on up to `threads` threads. Each chunk is the same one `chunk` gives, so a mesh
    /// made from a prepared world matches one made in turn.
    pub fn prepare(&mut self, positions: &[ChunkPos], threads: usize) {
        let log = prep_log_on();
        let t0 = std::time::Instant::now();
        let mut seen = HashSet::new();
        let mut missing: Vec<ChunkPos> = Vec::new();
        for &p in positions {
            if seen.insert(p) && !self.slots.contains_key(&p) {
                self.load_edits_for(p);
                missing.push(p);
            }
        }
        // Cache reads stay on this thread: the cache is one file and one writer.
        let mut ready: Vec<(ChunkPos, Chunk)> = Vec::with_capacity(missing.len());
        let mut to_make: Vec<ChunkPos> = Vec::new();
        for p in missing {
            let cached = if self.gen.outside(p) {
                None
            } else {
                self.gcache.as_mut().and_then(|c| c.get(p))
            };
            match cached {
                Some(c) => {
                    self.stats.cached += 1;
                    self.preload_columns(p);
                    ready.push((p, c));
                }
                None => to_make.push(p),
            }
        }
        // Generated chunks are encoded for the cache on the threads too, so the world thread only stores bytes.
        let t_lookup = t0.elapsed().as_secs_f64();
        let n_make = to_make.len();
        let encode = self.gcache.is_some();
        // `TERRANE_PREP_PAR_COLS=1`: the column records for the cache are made on the threads too, not one by one on this
        // thread after the batch (same values: the generator is deterministic).
        let par_cols = prep_par_cols_on() && encode;
        let make = |p: ChunkPos| {
            let c = self.gen.generate(p);
            let bytes = if encode && !self.gen.outside(p) {
                gencache::encode_chunk(&c)
            } else {
                Vec::new()
            };
            let cols = if par_cols && !self.gen.outside(p) {
                Some(self.gen.columns(p.lod, p.x, p.z))
            } else {
                None
            };
            (c, bytes, cols)
        };
        let made = if prep_group_on() {
            // Chunks stacked in one column share its column set (`Generator::columns`, about half the cost of a
            // chunk). Handed out one by one, several threads started the same stack at once and each built the set,
            // so the work grew with the thread count (the PC's 16 threads loaded a world slower than 8, 13 Dec).
            // One thread takes a whole stack instead, largest stacks first. Same chunks, same order out.
            let mut index: HashMap<(u8, i32, i32), usize> = HashMap::new();
            let mut groups: Vec<Vec<usize>> = Vec::new();
            for (i, p) in to_make.iter().enumerate() {
                let g = *index.entry((p.lod, p.x, p.z)).or_insert_with(|| {
                    groups.push(Vec::new());
                    groups.len() - 1
                });
                groups[g].push(i);
            }
            groups.sort_by_key(|g| std::cmp::Reverse(g.len()));
            let built = par_map(&groups, threads, |g| {
                g.iter().map(|&i| make(to_make[i])).collect::<Vec<_>>()
            });
            let mut out: Vec<Option<_>> = (0..to_make.len()).map(|_| None).collect();
            for (g, rs) in groups.iter().zip(built) {
                for (&i, r) in g.iter().zip(rs) {
                    out[i] = Some(r);
                }
            }
            out.into_iter()
                .map(|r| r.expect("every chunk is built once"))
                .collect()
        } else {
            par_map(&to_make, threads, |&p| make(p))
        };
        let t_gen = t0.elapsed().as_secs_f64();
        for (p, (c, bytes, cols)) in to_make.into_iter().zip(made) {
            self.stats.generated += 1;
            if let Some(gc) = self.gcache.as_mut().filter(|_| !self.gen.outside(p)) {
                // The cache holds the unedited chunk, so it is written before the edits go over it.
                gc.put_encoded(p, bytes);
                let cols = match cols {
                    Some(cols) => cols,
                    None => self.gen.columns(p.lod, p.x, p.z),
                };
                gc.put_columns(p.lod, p.x, p.z, &cols);
            }
            ready.push((p, c));
        }
        let t_write = t0.elapsed().as_secs_f64();
        for (p, mut c) in ready {
            if self.apply_edits(p, &mut c) {
                self.stats.loaded += 1;
            }
            self.tick += 1;
            self.bytes += c.bytes() + 64;
            self.slots.insert(
                p,
                Slot {
                    chunk: Arc::new(c),
                    used: self.tick,
                },
            );
        }
        if log {
            let t_end = t0.elapsed().as_secs_f64();
            eprintln!(
                "prepare reads {} generated {} | lookup {:.1} ms, generate {:.1} ms, write {:.1} ms, insert {:.1} ms, threads {}",
                positions.len(),
                n_make,
                t_lookup * 1e3,
                (t_gen - t_lookup) * 1e3,
                (t_write - t_gen) * 1e3,
                (t_end - t_write) * 1e3,
                threads
            );
        }
        if self.bytes > self.budget {
            self.evict(None);
        }
    }

    /// The view that meshing reads, of every chunk and edit the world holds. See `Shared`.
    pub fn shared(&self) -> Shared {
        self.snapshot(self.slots.keys().chain(self.edits.keys()).copied())
    }

    /// The view that meshing reads, holding only the chunks and edits at `positions` (the ones a batch reads, as
    /// `padding_positions` gives them). Cheap to take, and it does not borrow the world, so it can be read on
    /// other threads while the world prepares the next batch.
    pub fn shared_for(&self, positions: &[ChunkPos]) -> Shared {
        self.snapshot(positions.iter().copied())
    }

    fn snapshot(&self, positions: impl Iterator<Item = ChunkPos>) -> Shared {
        let mut chunks = HashMap::new();
        let mut edits = HashMap::new();
        for p in positions {
            if let Some(s) = self.slots.get(&p) {
                chunks.insert(p, s.chunk.clone());
            }
            if let Some(ov) = self.edits.get(&p) {
                edits.insert(p, ov.clone());
            }
        }
        Shared {
            gen: self.gen.clone(),
            chunks,
            edits,
            inner_leaves: self.inner_leaves,
            blend_rank: self.blend_rank.clone(),
        }
    }

    /// The chunk plus a one-cell border from its six neighbours, which is what the mesher needs.
    /// `open[f]` (faces in -x, +x, -y, +y, -z, +z order) treats that neighbour as empty, so the chunk
    /// gets a wall on that face. Use it on faces where the neighbour is drawn at another level.
    pub fn padded(&mut self, pos: ChunkPos, open: [bool; 6]) -> Vec<BlockId> {
        let reads = Self::padding_positions(pos, open);
        self.prepare(&reads, 1);
        // Only the chunks the mesh reads: `shared()` would copy every loaded chunk's handle on each call.
        self.shared_for(&reads).padded(pos, open)
    }

    /// Mesh with the given faces walled. All faces closed is the plain mesh.
    pub fn mesh_seams(&mut self, pos: ChunkPos, open: [bool; 6]) -> Mesh {
        let reads = Self::padding_positions(pos, open);
        self.prepare(&reads, 1);
        self.shared_for(&reads).mesh(pos, open)
    }

    pub fn mesh(&mut self, pos: ChunkPos) -> Mesh {
        self.mesh_seams(pos, [false; 6])
    }

    /// Lines for the player about damaged or unreadable save files, since the last call.
    pub fn take_save_notes(&mut self) -> Vec<String> {
        self.store
            .as_mut()
            .map_or_else(Vec::new, |s| s.take_notes())
    }

    /// Save every changed chunk's edits. Returns bytes written to disk.
    /// A failed cache write does not stop the save: it is counted in the cache's `stats.failed` and the
    /// chunks are tried again on the next flush. Edits stay marked as changed until their region is written.
    pub fn flush(&mut self) -> std::io::Result<usize> {
        let cached = self.gcache.as_mut().map_or(0, |c| c.flush().unwrap_or(0));
        let Some(st) = self.store.as_mut() else {
            self.edit_dirty.clear();
            return Ok(cached);
        };
        for p in &self.edit_dirty {
            // Changes inside a zone last for this run only; the zone's author saves them (an admin's `save`).
            if self.gen.in_zone(*p) {
                continue;
            }
            if let Some(ov) = self.edits.get(p) {
                st.save_edits(*p, ov);
            }
        }
        let written = st.flush()?;
        self.stats.saved += self.edit_dirty.len() as u64;
        self.edit_dirty.clear();
        Ok(cached + written)
    }
}

/// The chunk next to `pos` across face `f`, in -x, +x, -y, +y, -z, +z order. None below the bottom of the world.
fn neighbour(pos: ChunkPos, f: usize) -> Option<ChunkPos> {
    let s = if f & 1 == 0 { -1 } else { 1 };
    let mut np = pos;
    match f / 2 {
        0 => np.x += s,
        1 => np.y += s,
        _ => np.z += s,
    }
    (np.y * (CS as i32 * pos.cell()) >= crate::BUILD_MIN_Y).then_some(np)
}

/// The parts of a `World` that meshing reads, as an owned view, so several threads can mesh at once while the world
/// moves on. It holds `Arc`s to the chunks and edits it was taken from, so taking one copies no chunk. The disk cache
/// and the save file stay with the world: a chunk read here needs neither, and neither is safe to share between threads.
/// Every chunk read must be in the view (`World::shared_for` of the batch's padding positions, or `World::shared`), or
/// be generated here, and its saved edits must be loaded, which `prepare` does.
#[derive(Clone)]
pub struct Shared {
    gen: Arc<Generator>,
    chunks: HashMap<ChunkPos, Arc<Chunk>>,
    edits: HashMap<ChunkPos, Arc<Overrides>>,
    inner_leaves: bool,
    blend_rank: Option<Arc<Vec<u8>>>,
}

impl Shared {
    /// The generator the world uses, for the colour and seabed readers of a mesh.
    pub fn gen(&self) -> &Generator {
        &self.gen
    }

    /// The chunk at `pos` if this view holds it, without generating anything. The map reads loaded chunks only.
    pub fn loaded(&self, pos: ChunkPos) -> Option<&Chunk> {
        self.chunks.get(&pos).map(|c| &**c)
    }

    /// The chunk at `pos`: the memory copy when there is one, otherwise generated and edited here, and not kept.
    pub fn chunk(&self, pos: ChunkPos) -> Cow<'_, Chunk> {
        if let Some(c) = self.chunks.get(&pos) {
            return Cow::Borrowed(c);
        }
        let mut c = self.gen.generate(pos);
        if pos.lod == 0 {
            if let Some(ov) = self.edits.get(&pos) {
                ov.apply(&mut c);
            }
        } else {
            // Memory only, like the level-0 case above: the saved edits load with the chunk in `ensure`.
            let (lo, hi) = finest_box(pos);
            coarse_overlay(pos, &mut c, &live_edits_in(&self.edits, lo, hi));
        }
        Cow::Owned(c)
    }

    /// Whether the player removed the generated plant at voxel `i` of the level-0 chunk `pos`. Its edits must be
    /// loaded, which `World::prepare` does for every chunk it reads.
    pub fn plant_removed(&self, pos: ChunkPos, i: usize) -> bool {
        self.edits.get(&pos).is_some_and(|ov| ov.plant_removed(i))
    }

    /// `World::padded` for shared reads.
    pub fn padded(&self, pos: ChunkPos, open: [bool; 6]) -> Vec<BlockId> {
        let mut p = vec![0 as BlockId; P * P * P];
        let dense = self.chunk(pos).to_dense();
        for y in 0..CS {
            for z in 0..CS {
                for x in 0..CS {
                    p[pidx(x + 1, y + 1, z + 1)] = dense[idx(x, y, z)];
                }
            }
        }
        for (f, &closed) in open.iter().enumerate() {
            if closed {
                continue;
            }
            let Some(np) = neighbour(pos, f) else {
                // below the build range counts as solid
                for a in 0..CS {
                    for b in 0..CS {
                        p[pidx(a + 1, 0, b + 1)] = 1;
                    }
                }
                continue;
            };
            let (d, s) = (f / 2, if f & 1 == 0 { -1i32 } else { 1 });
            let n = self.chunk(np);
            let (from, to) = if s < 0 { (CS - 1, 0) } else { (0, CS + 1) };
            for a in 0..CS {
                for b in 0..CS {
                    let (src, dst) = match d {
                        0 => (idx(from, a, b), pidx(to, a + 1, b + 1)),
                        1 => (idx(a, from, b), pidx(a + 1, to, b + 1)),
                        _ => (idx(a, b, from), pidx(a + 1, b + 1, to)),
                    };
                    p[dst] = n.get(src);
                }
            }
        }
        p
    }

    /// The mesh of `pos` with these faces walled, as `World::mesh_seams`.
    pub fn mesh(&self, pos: ChunkPos, open: [bool; 6]) -> Mesh {
        // An all-air chunk has no mesh, so its neighbours need not be copied round it.
        if self
            .loaded(pos)
            .is_some_and(|c| c.palette == [crate::block::AIR])
        {
            return Mesh::default();
        }
        let p = self.padded(pos, open);
        self.mesh_from(pos, open, &p)
    }

    /// Blocks for block light: the chunk at `pos` with `REACH` cells of its 26 neighbours on every side, in the
    /// `light::flood_n` layout. Neighbours are read as the world has them (generated, edited or from memory), so a
    /// lantern across a chunk border reaches this chunk's cells. Only meaningful for the finest level.
    /// Returns `None` when none of the 27 chunks holds a lantern: their light is all zero, and the caller skips the
    /// flood. Each neighbour is read once, and its rows are copied in runs of `CS` cells.
    pub fn wide_padded(&self, pos: ChunkPos) -> Option<Vec<BlockId>> {
        let m = crate::light::REACH;
        let n = CS + 2 * m;
        // The palettes say whether a lantern can be there at all, which is the usual case: then no dense copy is made.
        let chunks: Vec<(i32, i32, i32, Cow<'_, Chunk>)> = (-1..=1i32)
            .flat_map(|dy| (-1..=1i32).flat_map(move |dz| (-1..=1i32).map(move |dx| (dx, dy, dz))))
            .map(|(dx, dy, dz)| {
                let np = ChunkPos::new(pos.lod, pos.x + dx, pos.y + dy, pos.z + dz);
                (dx, dy, dz, self.chunk(np))
            })
            .collect();
        let marks = crate::block::lamp_marks();
        let is_source = |b: BlockId| marks[(b >> 6) as usize] & (1 << (b & 63)) != 0;
        if !chunks
            .iter()
            .any(|(_, _, _, c)| c.may_contain_any(is_source))
        {
            return None;
        }
        // A source in a neighbour may still be out of reach: only a source inside the window lights this chunk. The
        // chunks whose palettes hold one are decoded first and searched, so a chunk with no source in reach skips the
        // copy of all 27 and the flood (most of the cost, light overhaul 17 Dec).
        let inside = |d: isize, c: usize| {
            let w = d * CS as isize + m as isize + c as isize;
            (0..n as isize).contains(&w)
        };
        let mut dense: Vec<Option<Vec<BlockId>>> = vec![None; chunks.len()];
        let mut any = false;
        for (k, (dx, dy, dz, c)) in chunks.iter().enumerate() {
            if !c.may_contain_any(is_source) {
                continue;
            }
            let d = c.to_dense();
            if !any {
                any = d.iter().enumerate().any(|(i, &b)| {
                    is_source(b) && {
                        let (x, z, y) = (i % CS, (i / CS) % CS, i / (CS * CS));
                        debug_assert_eq!(idx(x, y, z), i);
                        inside(*dx as isize, x)
                            && inside(*dy as isize, y)
                            && inside(*dz as isize, z)
                    }
                });
            }
            dense[k] = Some(d);
        }
        if !any {
            return None;
        }
        let dense: Vec<(i32, i32, i32, Vec<BlockId>)> = chunks
            .iter()
            .zip(dense)
            .map(|((dx, dy, dz, c), d)| (*dx, *dy, *dz, d.unwrap_or_else(|| c.to_dense())))
            .collect();
        let mut w = vec![0 as BlockId; n * n * n];
        for (dx, dy, dz, d) in &dense {
            // This neighbour's cell (0, 0, 0) sits at window offset (dx * CS + m) on each axis.
            let ox = *dx as isize * CS as isize + m as isize;
            let oy = *dy as isize * CS as isize + m as isize;
            let oz = *dz as isize * CS as isize + m as isize;
            // Clip the run of x cells to the window: x in [x0, x1) of the neighbour lands inside 0..n.
            let x0 = (-ox).clamp(0, CS as isize) as usize;
            let x1 = (n as isize - ox).clamp(0, CS as isize) as usize;
            if x0 >= x1 {
                continue;
            }
            for y in 0..CS {
                let wy = oy + y as isize;
                if wy < 0 || wy >= n as isize {
                    continue;
                }
                for z in 0..CS {
                    let wz = oz + z as isize;
                    if wz < 0 || wz >= n as isize {
                        continue;
                    }
                    let src = idx(x0, y, z);
                    let dst = (ox + x0 as isize) as usize + wz as usize * n + wy as usize * n * n;
                    w[dst..dst + (x1 - x0)].copy_from_slice(&d[src..src + (x1 - x0)]);
                }
            }
        }
        Some(w)
    }

    /// The mesh of `pos` from its padded blocks `p` (as `padded` returns them), so a caller that also needs the
    /// padded blocks, for block light, reads them once.
    pub fn mesh_from(&self, pos: ChunkPos, open: [bool; 6], p: &[BlockId]) -> Mesh {
        // Only water quads read the seabed depth, so a chunk with no water skips the sampling.
        let depth = if p.iter().any(|&b| crate::block::is_water(b)) {
            seabed::water_depths(&self.gen, pos)
        } else {
            Vec::new()
        };
        // A slab is half a cell, which a coarse cell cannot show: coarser levels draw it as its whole base block.
        let whole;
        let p = if pos.lod != 0 && p.iter().any(|&b| crate::block::is_slab(b)) {
            whole = p
                .iter()
                .map(|&b| crate::block::look_of(b))
                .collect::<Vec<BlockId>>();
            &whole[..]
        } else {
            p
        };
        // Neighbouring leaf faces are kept in the finest ring only, where the canopy is seen through.
        let inner = pos.lod == 0 && self.inner_leaves;
        // Connected ground is for the finest level only: distant rings skip it.
        let mut m = match &self.blend_rank {
            Some(rank) if pos.lod == 0 => mesh_padded_blend(p, &depth, inner, rank),
            _ => mesh_padded_opts(p, &depth, inner),
        };
        mark_seam_walls(&mut m.quads, open);
        // Water from a bucket is its own body (finest level only: coarse levels draw flow blocks for the far sea).
        if pos.lod == 0
            && !m.water.is_empty()
            && crate::mesh::pour_look()
            && p.iter().any(|&b| crate::block::is_flow(b))
        {
            crate::mesh::pour_water(&mut m, p);
        }
        if pos.lod != 0 {
            keep_water_tops(&mut m);
        }
        m
    }
}

/// Drops the side and underside faces of a coarse chunk's water, keeping only the surface (face 2, +y).
/// A coarse cell takes one block for its whole span, so a coarse water cell often stands beside a cell that rounded
/// to air where the real shore is land: the wall between them is not real, and it draws as a see-through slab
/// standing up from the sea. Real waterfalls and river banks are too small to show at these levels.
/// `TERRANE_PREP_PAR_COLS=1` turns on the parallel column records in `World::prepare` (off by default).
/// `TERRANE_PREP_LOG=1`: each `prepare` prints how its time splits between the cache lookup, generation,
/// the cache write and the insert. Read once.
fn prep_log_on() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| std::env::var_os("TERRANE_PREP_LOG").is_some_and(|v| v == "1"))
}

/// `TERRANE_PREP_GROUP=off` hands generation out chunk by chunk again instead of a column stack per thread.
fn prep_group_on() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| std::env::var("TERRANE_PREP_GROUP").map_or(true, |v| v.trim() != "off"))
}

fn prep_par_cols_on() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| std::env::var_os("TERRANE_PREP_PAR_COLS").is_some_and(|v| v == "1"))
}

pub fn keep_water_tops(m: &mut Mesh) {
    let mut at = 0;
    let keep = |q: u64| (q >> 28) & 7 == 2;
    m.water_corners.retain(|_| {
        at += 1;
        keep(m.water[at - 1])
    });
    let mut at = 0;
    m.water_depths.retain(|_| {
        at += 1;
        keep(m.water[at - 1])
    });
    let mut at = 0;
    m.water_ramps.retain(|_| {
        at += 1;
        keep(m.water[at - 1])
    });
    m.water.retain(|&q| keep(q));
    m.water_falls.clear();
}

/// Marks every solid quad that lies on a walled chunk face (`open`) with `SEAM_WALL_BIT`. Those walls stand
/// where a finer ring meets a coarser one, so their top can sit a block off the ground beside them. The renderer
/// shades them as ground (see terrane_app `mesh.rs`), which hides the one-block steps.
///
/// Face order: even faces point +x, +y, +z and odd faces -x, -y, -z (see `mesh.rs`). A face points away from the
/// block, so the air beyond it is at the opposite `open` index (`f ^ 1`), and the quad sits on the chunk's plane
/// at its far side (`CS - 1` for a plus face, `0` for a minus face).
pub fn mark_seam_walls(quads: &mut [u64], open: [bool; 6]) {
    let last = CS as u64 - 1;
    for q in quads.iter_mut() {
        let face = ((*q >> 28) & 7) as usize;
        let axis = face / 2;
        let coord = (*q >> (6 * axis)) & 63;
        let plus = face & 1 == 0;
        let on_plane = coord == if plus { last } else { 0 };
        if on_plane && open[face ^ 1] {
            *q |= 1u64 << SEAM_WALL_BIT;
        }
    }
}

/// Bit 56 of a solid quad: a seam wall (see `mark_seam_walls`). Bits 48-55 hold the ambient occlusion key.
pub const SEAM_WALL_BIT: u32 = 56;

impl crate::fluid::Cells for World {
    fn block(&mut self, p: [i32; 3]) -> BlockId {
        self.get_block(p[0], p[1], p[2])
    }

    fn put(&mut self, p: [i32; 3], block: BlockId) {
        self.set_block(p[0], p[1], p[2], block);
    }
}

#[cfg(test)]
mod border_tests {
    use super::*;

    #[test]
    fn coarse_water_keeps_only_its_top_faces() {
        use crate::mesh::{mesh_padded_depth, pidx, P, WATER};
        // A stone floor with a single water column: top plus four side faces, all against air.
        let mut p = vec![0 as crate::block::BlockId; P * P * P];
        for z in 0..P {
            for x in 0..P {
                p[pidx(x, 1, z)] = crate::block::Block::Stone as crate::block::BlockId;
            }
        }
        p[pidx(5, 2, 5)] = WATER;
        let mut m = mesh_padded_depth(&p, &[]);
        assert!(m.water.len() > 1);
        keep_water_tops(&mut m);
        assert!(m.water.iter().all(|&q| (q >> 28) & 7 == 2));
        assert_eq!(m.water.len(), 1);
        assert_eq!(m.water_corners.len(), 1);
        assert_eq!(m.water_depths.len(), 1);
        assert_eq!(m.water_ramps.len(), 1);
    }

    #[test]
    fn chunks_past_the_border_are_air_and_never_generated() {
        let mut w = World::new(7, 1 << 26, None).with_limit(crate::bounds::Limit::square(64));
        // Level 0, x = 10 covers blocks 320..352: past the 64-block border.
        assert_eq!(w.get_block(330, 10, 0), AIR);
        assert_eq!(w.stats.generated, 0);
        // Inside the border a chunk is generated as before.
        let _ = w.get_block(0, 10, 0);
        assert_eq!(w.stats.generated, 1);
    }
}

#[cfg(test)]
mod blend_world_bench {
    use super::*;

    /// Mesh cost on real generated terrain, with and without connected ground. Run by hand:
    /// `cargo test --release -p terrane_core blend_world_bench -- --ignored --nocapture`.
    #[test]
    #[ignore]
    fn blend_world_mesh_cost() {
        use crate::block::Block;
        let mut rank = vec![0u8; crate::block::ID_SPACE];
        // The game's ground set as far as the engine enum names it (the game-side ground table, `BLEND_GROUND`), same order.
        for (b, r) in [
            (Block::Grass, 11u8),
            (Block::ForestGrass, 10),
            (Block::OliveGrass, 9),
            (Block::PineGrass, 8),
            (Block::WornGrass, 7),
            (Block::Dirt, 6),
            (Block::Path, 5),
            (Block::Clay, 4),
            (Block::Sand, 3),
            (Block::Gravel, 2),
            (Block::Cobble, 19),
            (Block::Marble, 24),
            (Block::DarkStone, 13),
            (Block::Stone, 1),
        ] {
            rank[b as usize] = r;
        }
        let mut world = World::new(7, 1 << 30, None);
        let mut pos = Vec::new();
        for x in -6..6 {
            for z in -6..6 {
                for y in -1..3 {
                    pos.push(ChunkPos::new(0, x, y, z));
                }
            }
        }
        // Generate and mesh once so the timings are of meshing only.
        for &p in &pos {
            let _ = world.mesh_seams(p, [false; 6]);
        }
        let n = 3;
        let t0 = std::time::Instant::now();
        let mut quads_plain = 0usize;
        for _ in 0..n {
            quads_plain = pos
                .iter()
                .map(|&p| world.mesh_seams(p, [false; 6]).quads.len())
                .sum();
        }
        let plain = t0.elapsed().as_secs_f64() * 1000.0 / n as f64;
        world.blend_rank = Some(std::sync::Arc::new(rank));
        let t1 = std::time::Instant::now();
        let mut quads_blend = 0usize;
        for _ in 0..n {
            quads_blend = pos
                .iter()
                .map(|&p| world.mesh_seams(p, [false; 6]).quads.len())
                .sum();
        }
        let blend = t1.elapsed().as_secs_f64() * 1000.0 / n as f64;
        eprintln!(
            "real terrain, {} chunks: mesh plain {plain:.1} ms ({quads_plain} quads), blend {blend:.1} ms ({quads_blend} quads)",
            pos.len()
        );
    }
}
