//! Player edits as a delta over the seed. A changed chunk is stored as the blocks the player put in it: one
//! entry per voxel, its index in the chunk and its block. Loading a changed chunk means building the unedited
//! chunk (from the generator or the generated-chunk cache) and writing these entries over it.
//!
//! Two things follow from storing a delta rather than the whole chunk:
//! - The same entries over the same unedited chunk always give the same chunk, whatever order chunks loaded in.
//! - When the generator changes, an edit still sits on the new terrain. A whole-chunk save would keep the old
//!   terrain around the edit.
use crate::{chunk::Chunk, ChunkPos, CS, CS3};
use std::collections::BTreeMap;

/// Bytes per entry in an encoded delta: a u16 voxel index, then the block id.
const ENTRY: usize = 3;

/// The blocks a player has put in one chunk. Keyed by voxel index (see `chunk::idx`), so each voxel has one
/// entry and the last edit to it wins.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Overrides {
    cells: BTreeMap<u16, u8>,
}

impl Overrides {
    pub fn is_empty(&self) -> bool {
        self.cells.is_empty()
    }

    pub fn len(&self) -> usize {
        self.cells.len()
    }

    /// Record that voxel `i` of the chunk is now `block`.
    pub fn set(&mut self, i: usize, block: u8) {
        debug_assert!(i < CS3);
        self.cells.insert(i as u16, block);
    }

    /// The edited block at voxel `i`, if the player changed it.
    pub fn get(&self, i: usize) -> Option<u8> {
        self.cells.get(&(i as u16)).copied()
    }

    /// Write the edits over an unedited chunk.
    pub fn apply(&self, chunk: &mut Chunk) {
        if self.cells.is_empty() {
            return;
        }
        // One rebuild for the whole chunk. Setting voxels one at a time can repack the chunk for each new block type.
        let mut dense = chunk.to_dense();
        for (&i, &b) in &self.cells {
            dense[i as usize] = b;
        }
        *chunk = Chunk::from_dense(&dense);
    }

    pub fn encode(&self) -> Vec<u8> {
        let mut o = Vec::with_capacity(self.cells.len() * ENTRY);
        for (&i, &b) in &self.cells {
            o.extend(i.to_le_bytes());
            o.push(b);
        }
        o
    }

    /// Reads what `encode` wrote. None when the length is wrong or an index is outside a chunk.
    pub fn decode(b: &[u8]) -> Option<Self> {
        if !b.len().is_multiple_of(ENTRY) {
            return None;
        }
        let mut cells = BTreeMap::new();
        for e in b.chunks_exact(ENTRY) {
            let i = u16::from_le_bytes([e[0], e[1]]);
            if i as usize >= CS3 {
                return None;
            }
            cells.insert(i, e[2]);
        }
        Some(Self { cells })
    }
}

/// The chunks whose mesh can change when the block at world position (x, y, z) changes: its own chunk, and the
/// neighbour across each face the block sits on. A mesh reads one layer of blocks from each face neighbour and
/// nothing else, so these are the only chunks that need meshing again. All are at level of detail 0.
pub fn touched(x: i32, y: i32, z: i32) -> Vec<ChunkPos> {
    let c = CS as i32;
    let own = [x.div_euclid(c), y.div_euclid(c), z.div_euclid(c)];
    let local = [x.rem_euclid(c), y.rem_euclid(c), z.rem_euclid(c)];
    let mut out = vec![ChunkPos::new(0, own[0], own[1], own[2])];
    for a in 0..3 {
        let side = if local[a] == 0 {
            -1
        } else if local[a] == c - 1 {
            1
        } else {
            continue;
        };
        let mut p = own;
        p[a] += side;
        out.push(ChunkPos::new(0, p[0], p[1], p[2]));
    }
    out
}
