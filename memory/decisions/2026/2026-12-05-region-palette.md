# Region files name their blocks in a per-file palette (TRN3)

Status: Decided (5 Dec 2026, stage S4 of `memory/decisions/2026/2026-12-04-content-ids.md`). Refines that decision's
rule 4 with the details below; the rest of it stands.

## Decision
- A region file (`TRN3`) starts with a palette: the bare table names of the blocks its edits use. Each voxel of a
  chunk's delta is a `u16` index and a `u8` palette slot. Slot 255 marks a removed plant. A file holds at most 255
  names; a save that needs more fails with a message instead of writing a broken file.
- In memory a delta is still `Overrides::encode` with the table's ids, as before. Names are resolved only when a
  file is read (`from_file_body`) or written (`to_file_body`), once per file, not once per voxel on load.
- `TRN2` files (block numbers) are read through the game's legacy list (`orvale::ids::LEGACY_BLOCKS_V1`) and rewritten
  as `TRN3` on the next flush of that region. A `TRN2` file that cannot be read is kept as `.damaged`, as before.
- The engine takes the table as `BlockIds` (`RegionStore::open_with`). `RegionStore::open` keeps the unnamed form,
  which writes each block as `#<number>`, for the engine's own tests and tools.

## Why
- Renumbering or inserting blocks cannot change what a saved edit means: the file says the name.
- The first version put a name table in every chunk. On a 4-core Linux box, loading 4096 chunks with 300 edits each was
  28% slower than main, and the files were 72% bigger. The per-file palette brings both back to main's numbers
  (load 49 ms vs 49 to 55 ms on main; file 3.70 MB vs 3.70 MB). Flush takes about 50 ms more for that workload, one
  conversion pass per changed region, which runs on the save path.

## Not decided
- Worldmap (`terrane_core/src/bin/worldmap.rs`) opens the unnamed store, so it drops the game's named edits. It is a
  debug map; a fix would need the game's table in the engine bin, which the boundary guard does not allow.
