//! The world as the game sees it: ask for any chunk or block and it is loaded from disk,
//! taken from memory, or generated. Memory stays under a budget by dropping the chunks used longest ago.
use crate::{
    block::AIR,
    chunk::{idx, Chunk},
    edit::Overrides,
    gen::Generator,
    gencache::GenCache,
    mesh::{mesh_padded_opts, pidx, Mesh, P, WATER},
    plan::WorldPlan,
    region::RegionStore,
    seabed, ChunkPos, CS,
};
use std::{
    collections::{HashMap, HashSet},
    sync::Arc,
};

struct Slot {
    chunk: Chunk,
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
    pub gen: Generator,
    slots: HashMap<ChunkPos, Slot>,
    bytes: usize,
    pub budget: usize,
    tick: u64,
    store: Option<RegionStore>,
    gcache: Option<GenCache>,
    /// Every player edit, per level-0 chunk, as a delta over the unedited chunk. Kept whole in memory: it is
    /// small, and eviction never has to write anything. Loaded from `store` the first time a chunk is needed.
    edits: HashMap<ChunkPos, Overrides>,
    /// Chunks whose edits changed since the last `flush`.
    edit_dirty: HashSet<ChunkPos>,
    pub stats: Stats,
    /// Keep the faces between neighbouring leaf blocks (finest ring), for see-through canopies. Costs quads.
    pub inner_leaves: bool,
}

impl World {
    pub fn new(seed: u64, budget_bytes: usize, store: Option<RegionStore>) -> Self {
        let plan = Arc::new(WorldPlan::new(seed));
        Self {
            gen: Generator::new(plan.clone()),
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
        }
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

    /// Writes the player's edits of a level-0 chunk over it. Returns true when the chunk had any.
    fn apply_edits(&mut self, pos: ChunkPos, chunk: &mut Chunk) -> bool {
        if pos.lod != 0 {
            return false;
        }
        if !self.edits.contains_key(&pos) {
            let Some(ov) = self.store.as_mut().and_then(|s| s.load_edits(pos)) else {
                return false;
            };
            self.edits.insert(pos, ov);
        }
        self.edits[&pos].apply(chunk);
        true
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
        let mut chunk = match self.gcache.as_mut().and_then(|c| c.get(pos)) {
            Some(c) => {
                self.stats.cached += 1;
                self.preload_columns(pos);
                c
            }
            None => {
                self.stats.generated += 1;
                let c = self.gen.generate(pos);
                if let Some(gc) = self.gcache.as_mut() {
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
                chunk,
                used: self.tick,
            },
        );
        if self.bytes > self.budget {
            self.evict(pos);
        }
    }

    fn evict(&mut self, keep: ChunkPos) {
        let mut order: Vec<(u64, ChunkPos)> = self
            .slots
            .iter()
            .filter(|(p, _)| **p != keep)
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

    pub fn get_block(&mut self, x: i32, y: i32, z: i32) -> u8 {
        let (p, i) = Self::locate(x, y, z);
        self.chunk(p).get(i)
    }

    /// Change one block (a break is `block` = air). The change is kept as an edit, written to the saves on
    /// `flush`, and survives eviction and restarts.
    pub fn set_block(&mut self, x: i32, y: i32, z: i32, block: u8) {
        let (p, i) = Self::locate(x, y, z);
        self.ensure(p);
        let s = self.slots.get_mut(&p).unwrap();
        let before = s.chunk.bytes();
        s.chunk.set(i, block);
        self.bytes = self.bytes + s.chunk.bytes() - before;
        self.edits.entry(p).or_default().set(i, block);
        self.edit_dirty.insert(p);
    }

    /// Highest solid block in a column, searching down from `from`.
    pub fn surface_y(&mut self, x: i32, z: i32, from: i32) -> i32 {
        let mut y = from;
        while y > 0 && self.get_block(x, y, z) == AIR {
            y -= 1;
        }
        y
    }

    /// The chunk plus a one-cell border from its six neighbours, which is what the mesher needs.
    /// `open[f]` (faces in -x, +x, -y, +y, -z, +z order) treats that neighbour as empty, so the chunk
    /// gets a wall on that face. Use it on faces where the neighbour is drawn at another level.
    pub fn padded(&mut self, pos: ChunkPos, open: [bool; 6]) -> Vec<u8> {
        let mut p = vec![0u8; P * P * P];
        let dense = self.chunk(pos).to_dense();
        for y in 0..CS {
            for z in 0..CS {
                for x in 0..CS {
                    p[pidx(x + 1, y + 1, z + 1)] = dense[idx(x, y, z)];
                }
            }
        }
        for (f, (d, s)) in [(0, -1), (0, 1), (1, -1), (1, 1), (2, -1), (2, 1)]
            .into_iter()
            .enumerate()
        {
            if open[f] {
                continue;
            }
            let mut np = pos;
            match d {
                0 => np.x += s,
                1 => np.y += s,
                _ => np.z += s,
            }
            if np.y < 0 {
                // below the world counts as solid
                for a in 0..CS {
                    for b in 0..CS {
                        p[pidx(a + 1, 0, b + 1)] = 1;
                    }
                }
                continue;
            }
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

    /// Mesh with the given faces walled. All faces closed is the plain mesh.
    pub fn mesh_seams(&mut self, pos: ChunkPos, open: [bool; 6]) -> Mesh {
        let p = self.padded(pos, open);
        // Only water quads read the seabed depth, so a chunk with no water skips the sampling.
        let depth = if p.contains(&WATER) {
            seabed::water_depths(&self.gen, pos)
        } else {
            Vec::new()
        };
        // Neighbouring leaf faces are kept in the finest ring only, where the canopy is seen through.
        mesh_padded_opts(&p, &depth, pos.lod == 0 && self.inner_leaves)
    }

    pub fn mesh(&mut self, pos: ChunkPos) -> Mesh {
        self.mesh_seams(pos, [false; 6])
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
