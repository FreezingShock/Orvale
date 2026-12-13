//! Which ground is drawn already, by level: the pool asks it whether a chunk that arrives covers ground that a finer
//! chunk shows. It replaces a spot check of the finer cells, which missed a level-2 or coarser chunk whenever the cells
//! it sampled held no geometry (air, or solid ground with no visible face are never in the pool). A miss played the
//! reveal again over ground the player already saw, and the worker then dropped the finer chunks under it.
use std::collections::HashMap;
use terrane_core::ChunkPos;

/// Coarsest level the pool draws (`pool::MAX_LOD`).
const TOP: u8 = 7;

/// For each coarser cell, how many shown chunks of a finer level lie inside it.
#[derive(Default)]
pub struct ShownIndex {
    inside: HashMap<(u8, i32, i32, i32), u32>,
}

impl ShownIndex {
    /// A chunk became drawn: every coarser cell around it now holds one more.
    pub fn add(&mut self, pos: ChunkPos) {
        for lod in pos.lod + 1..=TOP {
            let k = (lod - pos.lod) as u32;
            *self
                .inside
                .entry((lod, pos.x >> k, pos.y >> k, pos.z >> k))
                .or_insert(0) += 1;
        }
    }

    /// A drawn chunk left (removed, or replaced).
    pub fn remove(&mut self, pos: ChunkPos) {
        for lod in pos.lod + 1..=TOP {
            let k = (lod - pos.lod) as u32;
            let key = (lod, pos.x >> k, pos.y >> k, pos.z >> k);
            if let Some(n) = self.inside.get_mut(&key) {
                *n -= 1;
                if *n == 0 {
                    self.inside.remove(&key);
                }
            }
        }
    }

    /// True when some drawn chunk of a finer level lies inside `pos`'s cell.
    pub fn finer_inside(&self, pos: ChunkPos) -> bool {
        self.inside.contains_key(&(pos.lod, pos.x, pos.y, pos.z))
    }

    pub fn clear(&mut self) {
        self.inside.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_coarse_cell_sees_any_finer_chunk_inside_it() {
        let mut s = ShownIndex::default();
        // A level-0 chunk at the edge of a level-2 cell, not in its middle.
        s.add(ChunkPos::new(0, 3, 0, 0));
        assert!(s.finer_inside(ChunkPos::new(2, 0, 0, 0)));
        assert!(s.finer_inside(ChunkPos::new(1, 1, 0, 0)));
        assert!(!s.finer_inside(ChunkPos::new(1, 0, 0, 0)));
        assert!(!s.finer_inside(ChunkPos::new(2, 1, 0, 0)));
        s.remove(ChunkPos::new(0, 3, 0, 0));
        assert!(!s.finer_inside(ChunkPos::new(2, 0, 0, 0)));
    }

    #[test]
    fn negative_cells_round_down() {
        let mut s = ShownIndex::default();
        s.add(ChunkPos::new(0, -1, -1, -1));
        assert!(s.finer_inside(ChunkPos::new(1, -1, -1, -1)));
        assert!(!s.finer_inside(ChunkPos::new(1, 0, 0, 0)));
    }
}
