//! A zone: a box of chunks whose blocks are authored by hand instead of generated. The game builds a zone from data and
//! hands it to the world, and the generator returns the zone's chunks (and air at coarser levels of detail) where
//! the terrain would have been. A zone is the same for every seed and is never cached or saved as an edit, so a
//! player's world file never holds it. The engine knows only boxes of blocks; what stands in one is the game's.

use crate::block::BlockId;
use crate::chunk::{idx, Chunk};
use crate::{ChunkPos, CS};
use std::collections::HashMap;
use std::sync::OnceLock;

/// An authored box of whole chunks at full detail.
#[derive(Clone, Debug, Default)]
pub struct Zone {
    /// The corner chunk with the lowest x, y and z.
    pub min: [i32; 3],
    /// Size in chunks along x, y and z.
    pub dims: [i32; 3],
    chunks: HashMap<[i32; 3], Chunk>,
}

impl Zone {
    pub fn new(min: [i32; 3], dims: [i32; 3]) -> Self {
        Self {
            min,
            dims,
            chunks: HashMap::new(),
        }
    }

    /// The block corner (lowest x, y, z) of the zone.
    pub fn origin(&self) -> [i32; 3] {
        self.min.map(|c| c * CS as i32)
    }

    /// The size in blocks.
    pub fn size(&self) -> [i32; 3] {
        self.dims.map(|c| c * CS as i32)
    }

    /// Whether the block (x, y, z) is inside the zone.
    pub fn contains_block(&self, x: i32, y: i32, z: i32) -> bool {
        let (o, s) = (self.origin(), self.size());
        [x, y, z]
            .iter()
            .enumerate()
            .all(|(a, v)| *v >= o[a] && *v < o[a] + s[a])
    }

    /// Whether a chunk at any level of detail overlaps the zone.
    pub fn overlaps(&self, p: ChunkPos) -> bool {
        let (x0, y0, z0) = p.origin();
        let size = CS as i32 * p.cell();
        let (o, s) = (self.origin(), self.size());
        [x0, y0, z0]
            .iter()
            .enumerate()
            .all(|(a, v)| *v < o[a] + s[a] && *v + size > o[a])
    }

    /// Set one block. Blocks outside the zone are ignored.
    pub fn set(&mut self, x: i32, y: i32, z: i32, block: BlockId) {
        if !self.contains_block(x, y, z) {
            return;
        }
        let c = CS as i32;
        let key = [x.div_euclid(c), y.div_euclid(c), z.div_euclid(c)];
        let i = idx(
            x.rem_euclid(c) as usize,
            y.rem_euclid(c) as usize,
            z.rem_euclid(c) as usize,
        );
        self.chunks
            .entry(key)
            .or_insert_with(|| Chunk::uniform(0))
            .set(i, block);
    }

    /// The block at (x, y, z): air outside the zone and where nothing was set.
    pub fn get(&self, x: i32, y: i32, z: i32) -> BlockId {
        let c = CS as i32;
        let key = [x.div_euclid(c), y.div_euclid(c), z.div_euclid(c)];
        self.chunks.get(&key).map_or(0, |ch| {
            ch.get(idx(
                x.rem_euclid(c) as usize,
                y.rem_euclid(c) as usize,
                z.rem_euclid(c) as usize,
            ))
        })
    }

    /// The chunk the generator returns for `p`: the zone's own at full detail, air at a coarser level, and `None`
    /// where the zone does not reach.
    pub fn chunk(&self, p: ChunkPos) -> Option<Chunk> {
        if !self.overlaps(p) {
            return None;
        }
        if p.lod > 0 {
            return Some(Chunk::uniform(0));
        }
        Some(
            self.chunks
                .get(&[p.x, p.y, p.z])
                .cloned()
                .unwrap_or_else(|| Chunk::uniform(0)),
        )
    }
}

/// A zone built the first time a chunk inside it is wanted, so a game that never goes there never pays for it.
pub struct LazyZone {
    pub min: [i32; 3],
    pub dims: [i32; 3],
    make: Box<dyn Fn() -> Zone + Send + Sync>,
    built: OnceLock<Zone>,
}

impl LazyZone {
    pub fn new(
        min: [i32; 3],
        dims: [i32; 3],
        make: impl Fn() -> Zone + Send + Sync + 'static,
    ) -> Self {
        Self {
            min,
            dims,
            make: Box::new(make),
            built: OnceLock::new(),
        }
    }

    /// The zone, built on first use.
    pub fn zone(&self) -> &Zone {
        self.built.get_or_init(|| (self.make)())
    }

    /// Whether a chunk at any level of detail overlaps the box. Needs no build.
    pub fn overlaps(&self, p: ChunkPos) -> bool {
        Zone::new(self.min, self.dims).overlaps(p)
    }

    /// See `Zone::chunk`. Builds the zone the first time a chunk inside it is asked for.
    pub fn chunk(&self, p: ChunkPos) -> Option<Chunk> {
        self.overlaps(p).then(|| self.zone().chunk(p)).flatten()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_zone_serves_its_blocks_and_air_around_them() {
        let mut z = Zone::new([-10, 0, -10], [2, 1, 2]);
        z.set(-320, 5, -320, 7);
        z.set(-257, 31, -257, 9);
        z.set(0, 0, 0, 3); // outside: ignored
        assert_eq!(z.get(-320, 5, -320), 7);
        assert_eq!(z.get(-257, 31, -257), 9);
        assert_eq!(z.get(0, 0, 0), 0);
        let c = z.chunk(ChunkPos::new(0, -10, 0, -10)).unwrap();
        assert_eq!(c.get(idx(0, 5, 0)), 7);
        assert!(z.chunk(ChunkPos::new(0, 0, 0, 0)).is_none());
        // A coarse chunk over the zone is air, so no terrain shows through.
        let coarse = z.chunk(ChunkPos::new(2, -3, 0, -3)).unwrap();
        assert_eq!(coarse.get(idx(0, 0, 0)), 0);
    }
}
