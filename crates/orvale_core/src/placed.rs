//! Which cells hold a Mining block or log the player put down, so breaking it again trains no skill. Only placing
//! records a cell: a tree grown from a planted sapling is never in the set. Kept per world folder, so it is saved and
//! read with that world's banners and signs.

use crate::{
    gameplay::loot::break_xp_skill,
    save::store::{read_backed, write_atomic},
};
use std::{collections::BTreeSet, fs, io, path::Path};
use terrane_core::block::BlockId;

pub const FILE: &str = "placed.dat";
const HEADER: &str = "ORVALE-PLACED 1";

#[derive(Default)]
pub struct Placed {
    cells: BTreeSet<[i32; 3]>,
    dirty: bool,
    writable: bool,
}

impl Placed {
    /// The set saved in `world_folder`. A file that cannot be read is left alone, never written over.
    pub fn load(world_folder: &Path, writable: bool) -> Placed {
        let l = read_backed(
            &world_folder.join(FILE),
            "Your placed-block records",
            |text| {
                if text.lines().next() == Some(HEADER) {
                    Ok(decode(text))
                } else {
                    Err("not a placed-blocks file".to_owned())
                }
            },
        );
        let (cells, writable) = (l.value.unwrap_or_default(), writable && l.writable);
        Placed {
            cells,
            dirty: false,
            writable,
        }
    }

    /// A block went down at `cell`. Any other block there clears an old mark.
    pub fn put(&mut self, block: BlockId, cell: [i32; 3]) {
        if break_xp_skill(block).is_some() {
            self.dirty |= self.cells.insert(cell);
        } else {
            self.take(cell);
        }
    }

    /// The block at `cell` broke. True when the player had put it there.
    pub fn take(&mut self, cell: [i32; 3]) -> bool {
        let was = self.cells.remove(&cell);
        self.dirty |= was;
        was
    }

    /// Writes the set when it changed since the last write.
    pub fn save(&mut self, world_folder: &Path) -> io::Result<()> {
        if !self.writable || !self.dirty {
            return Ok(());
        }
        let mut out = format!("{HEADER}\n");
        for [x, y, z] in &self.cells {
            out.push_str(&format!("{x} {y} {z}\n"));
        }
        fs::create_dir_all(world_folder)?;
        write_atomic(&world_folder.join(FILE), out.as_bytes())?;
        self.dirty = false;
        Ok(())
    }
}

fn decode(text: &str) -> BTreeSet<[i32; 3]> {
    text.lines()
        .skip(1)
        .filter_map(|l| {
            let mut n = l.split(' ').map(|w| w.parse().ok());
            Some([n.next()??, n.next()??, n.next()??])
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use terrane_core::block::Block;

    #[test]
    fn a_placed_log_is_remembered_across_a_save_and_forgotten_once_broken() {
        let dir = std::env::temp_dir().join(format!("orvale_placed_{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        let mut p = Placed::load(&dir, true);
        p.put(Block::Trunk as BlockId, [1, -2, 3]);
        p.save(&dir).unwrap();
        let mut again = Placed::load(&dir, true);
        assert!(again.take([1, -2, 3]));
        assert!(!again.take([1, -2, 3]));
        // A sapling put where a placed log was: the tree that grows from it counts.
        again.put(Block::Trunk as BlockId, [0, 0, 0]);
        again.put(Block::Plank as BlockId, [0, 0, 0]);
        assert!(!again.take([0, 0, 0]));
        let _ = fs::remove_dir_all(&dir);
    }
}
