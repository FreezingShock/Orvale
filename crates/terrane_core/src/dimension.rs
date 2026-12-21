//! A dimension: a second world with its own seed, border and save folder. The engine knows only the numbers; the
//! game names each dimension and decides when to swap. See `docs/engine/` and the dimensions plan.

use crate::{block::BlockId, bounds::Limit, region::RegionStore, world::World};
use std::{collections::HashMap, path::Path, sync::Arc};

/// What a dimension is made of. `id` 0 is the main world by convention.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DimensionSpec {
    pub id: u32,
    pub seed: u64,
    /// Memory budget for its chunk slots, in bytes.
    pub budget: usize,
    /// Square border, or none for endless terrain.
    pub limit: Option<Limit>,
    /// Save folder name under the saves root, e.g. `dim_3`. Empty means no saves.
    pub save_dir: String,
}

impl DimensionSpec {
    /// Opens the dimension's world over `plan`, with its saves under `saves_root/save_dir`.
    pub fn open(
        &self,
        plan: Arc<crate::plan::WorldPlan>,
        saves_root: Option<&Path>,
    ) -> std::io::Result<World> {
        let store = match saves_root {
            Some(root) if !self.save_dir.is_empty() => {
                Some(RegionStore::open(root.join(&self.save_dir))?)
            }
            _ => None,
        };
        let w = World::with_plan(plan, self.budget, store);
        Ok(match self.limit {
            Some(l) => w.with_limit(l),
            None => w,
        })
    }
}

/// How a broken block comes back. Authored per block by the game; nothing is in the table by default.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Respawn {
    #[default]
    Never,
    /// The generated block is written back at once, as no edit.
    Instant,
}

/// Designer table: block id -> respawn rule. A block with no row takes the table's fallback (`Never` unless
/// `with_fallback` says otherwise), so a dimension can make every block of its map restore itself and list only the
/// exceptions.
#[derive(Clone, Debug, Default)]
pub struct RespawnTable(HashMap<BlockId, Respawn>, Respawn);

impl RespawnTable {
    pub fn set(&mut self, id: BlockId, r: Respawn) {
        self.0.insert(id, r);
    }
    /// A table where every block without a row takes `rule`.
    pub fn with_fallback(rule: Respawn) -> Self {
        Self(HashMap::new(), rule)
    }
    pub fn get(&self, id: BlockId) -> Respawn {
        self.0.get(&id).copied().unwrap_or(self.1)
    }
    pub fn is_empty(&self) -> bool {
        self.0.is_empty() && self.1 == Respawn::default()
    }
}

/// Breaks the block at a cell. A generated (never edited) block whose rule is `Instant` is restored as no edit and
/// `true` is returned; otherwise the block becomes `air` as a normal edit. Player-edited cells never respawn.
pub fn break_block(
    world: &mut World,
    table: &RespawnTable,
    x: i32,
    y: i32,
    z: i32,
    air: BlockId,
) -> bool {
    let id = world.get_block(x, y, z);
    if !world.is_edited(x, y, z) && table.get(id) == Respawn::Instant {
        let g = world.generated_block(x, y, z);
        world.set_block_raw(x, y, z, g);
        return true;
    }
    world.set_block(x, y, z, air);
    false
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{block::AIR, plan::WorldPlan};

    fn tmp(name: &str) -> std::path::PathBuf {
        let d = std::env::temp_dir().join(format!("terrane_dim_{}_{}", name, std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        d
    }

    fn spec(id: u32) -> DimensionSpec {
        DimensionSpec {
            id,
            seed: 7,
            budget: 64 << 20,
            limit: Some(Limit::square(32)),
            save_dir: format!("dim_{id}"),
        }
    }

    fn solid_cell(w: &mut World) -> (i32, i32, i32) {
        let y = (0..200)
            .rev()
            .find(|&y| w.get_block(0, y, 0) != AIR)
            .expect("ground");
        (0, y, 0)
    }

    #[test]
    fn edits_save_in_own_folder_only() {
        let root = tmp("save");
        let s = spec(3);
        let mut w = s
            .open(Arc::new(WorldPlan::new(s.seed)), Some(&root))
            .unwrap();
        let (x, y, z) = solid_cell(&mut w);
        w.set_block(x, y, z, AIR);
        w.flush().unwrap();
        let entries: Vec<_> = std::fs::read_dir(&root)
            .unwrap()
            .map(|e| e.unwrap().file_name())
            .collect();
        assert_eq!(entries, vec![std::ffi::OsString::from("dim_3")]);
        let mut again = s
            .open(Arc::new(WorldPlan::new(s.seed)), Some(&root))
            .unwrap();
        assert_eq!(again.get_block(x, y, z), AIR);
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn limit_is_honoured() {
        let s = spec(1);
        let mut w = s.open(Arc::new(WorldPlan::new(s.seed)), None).unwrap();
        assert!((0..200).all(|y| w.get_block(500, y, 500) == AIR));
    }

    #[test]
    fn raw_write_records_no_edit() {
        let s = spec(2);
        let mut w = s.open(Arc::new(WorldPlan::new(s.seed)), None).unwrap();
        let (x, y, z) = solid_cell(&mut w);
        w.set_block_raw(x, y, z, AIR);
        assert_eq!(w.get_block(x, y, z), AIR);
        assert!(!w.is_edited(x, y, z));
    }

    #[test]
    fn respawn_only_unedited_cells() {
        let s = spec(4);
        let mut w = s.open(Arc::new(WorldPlan::new(s.seed)), None).unwrap();
        let (x, y, z) = solid_cell(&mut w);
        let id = w.get_block(x, y, z);
        let mut t = RespawnTable::default();
        assert!(
            !break_block(&mut w, &t, x, y, z, AIR),
            "empty table never respawns"
        );
        assert_eq!(w.get_block(x, y, z), AIR);
        // Player places the block back: now edited, so it must not respawn.
        w.set_block(x, y, z, id);
        t.set(id, Respawn::Instant);
        assert!(!break_block(&mut w, &t, x, y, z, AIR));
        assert_eq!(w.get_block(x, y, z), AIR);
        // A fresh, never-edited cell regrows.
        let (x2, y2, z2) = (
            1,
            (0..200)
                .rev()
                .find(|&y| w.get_block(1, y, 0) != AIR)
                .unwrap(),
            0,
        );
        let id2 = w.get_block(x2, y2, z2);
        t.set(id2, Respawn::Instant);
        assert!(break_block(&mut w, &t, x2, y2, z2, AIR));
        assert_eq!(w.get_block(x2, y2, z2), id2);
        assert!(!w.is_edited(x2, y2, z2));
    }

    #[test]
    fn authored_world_reads_its_function_and_keeps_edits() {
        let s = spec(5);
        let f: crate::gen::BlockFn = Arc::new(|_, _, y0, step, out| {
            for (i, b) in out.iter_mut().enumerate() {
                *b = if y0 + i as i32 * step < 10 { 1 } else { AIR };
            }
        });
        let mut w = s
            .open(Arc::new(WorldPlan::new(s.seed)), None)
            .unwrap()
            .with_blocks(f);
        assert_eq!(w.get_block(3, 9, -4), 1);
        assert_eq!(w.get_block(3, 10, -4), AIR);
        w.set_block(3, 9, -4, AIR);
        assert_eq!(w.get_block(3, 9, -4), AIR);
        assert!(w.is_edited(3, 9, -4));
    }
}
