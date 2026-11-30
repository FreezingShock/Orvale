//! The world as the game sees it: ask for any chunk or block and it is loaded from disk,
//! taken from memory, or generated. Memory stays under a budget by dropping the chunks used longest ago.
use crate::{
    block::AIR,
    chunk::{idx, Chunk},
    gen::Generator,
    gencache::GenCache,
    mesh::{mesh_padded_opts, pidx, Mesh, P},
    plan::WorldPlan,
    region::RegionStore,
    seabed, ChunkPos, CS,
};
use std::{collections::HashMap, sync::Arc};
struct Slot {
    chunk: Chunk,
    used: u64,
    dirty: bool,
}
#[derive(Default, Debug, Clone)]
pub struct Stats {
    pub generated: u64,
    pub loaded: u64,
    /// Chunks read from the generated-chunk cache (`gencache`) instead of generated.
    pub cached: u64,
    pub hits: u64,
    pub evicted: u64,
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
    pub stats: Stats,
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
            stats: Stats::default(),
        }
    }
    /// Adds the generated-chunk cache. Chunks saved by a player still come from the saves first; the cache
    /// only replaces generation. `None` leaves generation as it was.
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
    fn ensure(&mut self, pos: ChunkPos) {
        self.tick += 1;
        if let Some(s) = self.slots.get_mut(&pos) {
            s.used = self.tick;
            self.stats.hits += 1;
            return;
        }
        let saved = if pos.lod == 0 {
            self.store.as_mut().and_then(|s| s.load(pos))
        } else {
            None
        };
        let chunk = match saved {
            Some(c) => {
                self.stats.loaded += 1;
                c
            }
            None => match self.gcache.as_mut().and_then(|c| c.get(pos)) {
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
            },
        };
        self.bytes += chunk.bytes() + 64;
        self.slots.insert(
            pos,
            Slot {
                chunk,
                used: self.tick,
                dirty: false,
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
            if s.dirty {
                if let Some(st) = self.store.as_mut() {
                    st.save(p, &s.chunk);
                    self.stats.saved += 1;
                }
            }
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
    /// Change one block. The chunk is marked changed and will be saved when it leaves memory or on `flush`.
    pub fn set_block(&mut self, x: i32, y: i32, z: i32, block: u8) {
        let (p, i) = Self::locate(x, y, z);
        self.ensure(p);
        let s = self.slots.get_mut(&p).unwrap();
        let before = s.chunk.bytes();
        s.chunk.set(i, block);
        s.dirty = true;
        self.bytes = self.bytes + s.chunk.bytes() - before;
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
            // An open side face still reads its neighbour for water. A neighbour drawn at another level
            // is not in the mesh, so an air pad here walls off water that carries on past the seam, and
            // those walls show as vertical streaks. Top and bottom faces stay open, so a surface is never
            // hidden by a pad. Air and solid pads are unchanged.
            let open_side = open[f] && d != 1;
            if open[f] && !open_side {
                continue;
            }
            if open_side {
                // Only water on this chunk's own edge can be walled, so the neighbour is read only then.
                let edge = if s < 0 { 0 } else { CS - 1 };
                let has_water = (0..CS).any(|a| {
                    (0..CS).any(|b| {
                        let i = match d {
                            0 => idx(edge, a, b),
                            1 => idx(a, edge, b),
                            _ => idx(a, b, edge),
                        };
                        dense[i] == crate::mesh::WATER
                    })
                });
                if !has_water {
                    continue;
                }
            }
            let mut np = pos;
            match d {
                0 => np.x += s,
                1 => np.y += s,
                _ => np.z += s,
            }
            if np.y < 0 {
                if open_side {
                    continue;
                }
                // below the world counts as solid
                for a in 0..CS {
                    for b in 0..CS {
                        p[pidx(a + 1, 0, b + 1)] = 1;
                    }
                }
                continue;
            }
            let (from, to) = if s < 0 { (CS - 1, 0) } else { (0, CS + 1) };
            if open_side {
                // Water on the neighbour's edge follows from its columns: a cell is water when it is at or
                // under the sea line and its column's low ground is under it (see `gen::build`). Reading the
                // columns avoids generating the neighbour chunk, which the open face would not draw.
                let cols = self.gen.columns(pos.lod, np.x, np.z);
                let cell = pos.cell();
                let oy = pos.origin().1;
                let is_water = |col: usize, j: usize| {
                    let y = oy + j as i32 * cell;
                    y <= crate::SEA && y + cell - 1 > cols[col].low
                };
                for a in 0..CS {
                    for b in 0..CS {
                        let (col, j, dst) = match d {
                            0 => (from + b * CS, a, pidx(to, a + 1, b + 1)),
                            _ => (a + from * CS, b, pidx(a + 1, b + 1, to)),
                        };
                        p[dst] = if is_water(col, j) {
                            crate::mesh::WATER
                        } else {
                            0
                        };
                    }
                }
                continue;
            }
            let n = self.chunk(np);
            for a in 0..CS {
                for b in 0..CS {
                    let (src, dst) = match d {
                        0 => (idx(from, a, b), pidx(to, a + 1, b + 1)),
                        1 => (idx(a, from, b), pidx(a + 1, to, b + 1)),
                        _ => (idx(a, b, from), pidx(a + 1, b + 1, to)),
                    };
                    let v = n.get(src);
                    p[dst] = if open[f] && v != crate::mesh::WATER {
                        0
                    } else {
                        v
                    };
                }
            }
        }
        p
    }
    /// Mesh with the given faces walled. All faces closed is the plain mesh.
    pub fn mesh_seams(&mut self, pos: ChunkPos, open: [bool; 6]) -> Mesh {
        let p = self.padded(pos, open);
        let depth = seabed::water_depths(&self.gen, pos);
        // Neighbouring leaf faces are kept in the finest ring only, where the canopy is seen through.
        mesh_padded_opts(&p, &depth, pos.lod == 0)
    }
    pub fn mesh(&mut self, pos: ChunkPos) -> Mesh {
        self.mesh_seams(pos, [false; 6])
    }
    /// Save every changed chunk still in memory. Returns bytes written to disk.
    /// A failed cache write does not stop the save: it is counted in the cache's `stats.failed` and the
    /// chunks are tried again on the next flush.
    pub fn flush(&mut self) -> std::io::Result<usize> {
        let cached = self.gcache.as_mut().map_or(0, |c| c.flush().unwrap_or(0));
        let Some(st) = self.store.as_mut() else {
            return Ok(cached);
        };
        for (p, s) in self.slots.iter_mut() {
            if s.dirty {
                st.save(*p, &s.chunk);
                s.dirty = false;
                self.stats.saved += 1;
            }
        }
        Ok(cached + st.flush()?)
    }
}
