# Decision: saves hold player edits as a delta over the seed

Status: Decided (3 Dec 2026, thread "Add block breaking, placing and saved edits")

## Decisions
- A save stores, for each changed level-0 chunk, the blocks the player put there: one entry per voxel (u16 index, u8 block). It does not store the whole chunk. Code: `edit.rs` (`Overrides`, `touched`), `region.rs` (`save_edits`, `load_edits`).
- Loading a changed chunk builds the unedited chunk first (generator or generated-chunk cache), then writes the edits over it. The cache never receives an edited chunk, because the edits are applied after the cache is read or written.
- Save files are `saves/seed_<seed>/d.<x>.<y>.<z>.trn`, format `TRN2`. The old whole-chunk `r.*.trn` files are left on disk and are no longer read. Crater digs made before this change will not show in the world.
- Edits live in `World::edits` in memory and are written on `flush`. Eviction never writes, because the edit map is the source of truth.
- Edits apply at level of detail 0 only, as before. Far levels still show generated terrain (see PITFALLS, "Edits may not show past the finest ring").
- `raycast` (`ray.rs`) walks the voxel grid cell by cell. Targets are any block but air and water. The ray passes through water. Reach is capped at 256 blocks.
- `edit::touched(x, y, z)` returns the chunk and the face neighbours that the block sits on. The mesher reads face neighbours only, so nothing else needs meshing again.

**Why:** A whole-chunk save freezes the old generator's terrain around each edit, so a generator change would bring back stale ground. A delta stays small and keeps its meaning when the terrain changes. The same edits over the same unedited chunk give the same result whatever order chunks load in.

## Cost and side effects
- `region.rs` and `lib.rs` are in `gencache::SOURCES`, so the generated-chunk cache hash changes. The first run after merge builds the cache cold.
- An edited chunk now needs its unedited base (cache or generation) on load, where before it was read straight from the save. Only edited chunks pay this.

## Planned
- The app wiring (break and place keys, target outline, remeshing touched chunks) waits for the `main.rs` split to merge.
- Decide whether break removes one block (block scale, as the fixed points say) or keeps the current radius-3 crater. The current dig still runs and now saves as a delta.
