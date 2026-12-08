//! Player edits as a delta over the seed. A changed chunk is stored as the blocks the player put in it: one
//! entry per voxel, its index in the chunk and its block. Loading a changed chunk means building the unedited
//! chunk (from the generator or the generated-chunk cache) and writing these entries over it.
//!
//! Two things follow from storing a delta rather than the whole chunk:
//! - The same entries over the same unedited chunk always give the same chunk, whatever order chunks loaded in.
//! - When the generator changes, an edit still sits on the new terrain. A whole-chunk save would keep the old
//!   terrain around the edit.
use crate::block::BlockId;
use crate::{chunk::Chunk, ChunkPos, CS, CS3};
use std::collections::{BTreeMap, BTreeSet};

/// Bytes per entry in an encoded delta: a u16 voxel index, then the block id (or `PLANT_GONE`).
const ENTRY: usize = 4;

/// The marker that says a generated plant at this voxel was removed, rather than a block. Never a block id: the
/// block table is far shorter than 255 entries.
pub const PLANT_GONE: BlockId = BlockId::MAX;

/// The blocks a player has put in one chunk, and the generated plants the player has removed from it. Keyed by
/// voxel index (see `chunk::idx`), so each voxel has one block entry and the last edit to it wins.
///
/// A removed plant is a separate record from the block at its voxel: placing a block on a removed plant's cell and
/// breaking it again leaves the plant gone.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Overrides {
    cells: BTreeMap<u16, BlockId>,
    plants: BTreeSet<u16>,
}

impl Overrides {
    pub fn is_empty(&self) -> bool {
        self.cells.is_empty() && self.plants.is_empty()
    }

    pub fn len(&self) -> usize {
        self.cells.len() + self.plants.len()
    }

    /// Record that voxel `i` of the chunk is now `block`.
    pub fn set(&mut self, i: usize, block: BlockId) {
        debug_assert!(i < CS3);
        debug_assert!(block != PLANT_GONE, "PLANT_GONE is a marker, not a block");
        self.cells.insert(i as u16, block);
    }

    /// Record that the generated plant at voxel `i` is removed. It stays removed until the chunk is regenerated.
    pub fn remove_plant(&mut self, i: usize) {
        debug_assert!(i < CS3);
        self.plants.insert(i as u16);
    }

    /// Whether the generated plant at voxel `i` was removed by the player.
    pub fn plant_removed(&self, i: usize) -> bool {
        self.plants.contains(&(i as u16))
    }

    /// The edited block at voxel `i`, if the player changed it.
    pub fn get(&self, i: usize) -> Option<BlockId> {
        self.cells.get(&(i as u16)).copied()
    }

    /// The block entries as (voxel index, block), in index order. Removed plants are not included.
    pub fn cells(&self) -> impl Iterator<Item = (usize, BlockId)> + '_ {
        self.cells.iter().map(|(&i, &b)| (i as usize, b))
    }

    /// The plants the player removed, as voxel indices in order.
    pub fn removed_plants(&self) -> impl Iterator<Item = usize> + '_ {
        self.plants.iter().map(|&i| i as usize)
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
        let mut o = Vec::with_capacity(self.len() * ENTRY);
        for (&i, &b) in &self.cells {
            o.extend(i.to_le_bytes());
            o.extend(b.to_le_bytes());
        }
        for &i in &self.plants {
            o.extend(i.to_le_bytes());
            o.extend(PLANT_GONE.to_le_bytes());
        }
        o
    }

    /// Reads what `encode` wrote. None when the length is wrong or an index is outside a chunk.
    pub fn decode(b: &[u8]) -> Option<Self> {
        if !b.len().is_multiple_of(ENTRY) {
            return None;
        }
        let mut cells = BTreeMap::new();
        let mut plants = BTreeSet::new();
        for e in b.chunks_exact(ENTRY) {
            let i = u16::from_le_bytes([e[0], e[1]]);
            if i as usize >= CS3 {
                return None;
            }
            if u16::from_le_bytes([e[2], e[3]]) == PLANT_GONE {
                plants.insert(i);
            } else {
                cells.insert(i, u16::from_le_bytes([e[2], e[3]]));
            }
        }
        Some(Self { cells, plants })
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
    // A block on a chunk's corner column (an edge in both x and z) is also read by the chunk across the corner: a
    // game's diagonal connections (a fence rail) look at it.
    let side = |l: i32| match l {
        0 => Some(-1),
        l if l == c - 1 => Some(1),
        _ => None,
    };
    if let (Some(sx), Some(sz)) = (side(local[0]), side(local[2])) {
        out.push(ChunkPos::new(0, own[0] + sx, own[1], own[2] + sz));
    }
    out
}

#[cfg(test)]
mod plant_tests {
    use super::*;

    #[test]
    fn a_removed_plant_survives_a_round_trip_with_a_block_on_its_cell() {
        let mut ov = Overrides::default();
        ov.remove_plant(5);
        // A block placed on the removed plant's cell does not bring the plant back.
        ov.set(5, 7);
        ov.remove_plant(9);
        let back = Overrides::decode(&ov.encode()).expect("decodes");
        assert_eq!(back, ov);
        assert!(back.plant_removed(5) && back.plant_removed(9));
        assert!(!back.plant_removed(6));
        assert_eq!(back.get(5), Some(7));
        assert_eq!(back.len(), 3);
    }

    #[test]
    fn a_save_with_no_plant_records_still_decodes() {
        // Index 1 and block 3, each a little-endian u16 (the entry is 4 bytes).
        let ov = Overrides::decode(&[1, 0, 3, 0]).expect("decodes");
        assert_eq!(ov.get(1), Some(3));
        assert!(!ov.plant_removed(1));
    }
}
