# World saves: region files and edit deltas (`terrane_core`)

## Purpose

Store only what a player changed. Each changed chunk is a delta over the seed: the blocks the player put in it. Everything
else regrows from the seed, so a save stays small and never stores terrain. The game's player file (bag, position) is a
separate format; see `game/player-save-and-settings.md`.

## Key files and entry points

- `crates/terrane_core/src/edit.rs`: `Overrides`, one chunk's delta. A set of `(index, block)` cells plus a removed-plant
  set. `set`, `remove_plant`, `plant_removed`, `apply` (writes the delta over a chunk), `encode` and `decode`.
  `PLANT_GONE = 255` marks a removed generated plant in a saved cell. `touched(x, y, z)` lists the chunks a block
  belongs to.
- `crates/terrane_core/src/region.rs`: `RegionStore`. One file per 16 x 16 x 16 block of chunks, named
  `d.<x>.<y>.<z>.trn`. Entry points: `open`, `open_with` (takes `BlockIds`), `save_edits`, `load_edits`,
  `load_edits_in` (a box of chunks, for coarse levels), `flush`. Also `encode` and `decode`, the whole-chunk codec the
  gen cache uses.
- `crates/terrane_core/src/region.rs` module docs describe the formats in detail. Read them before changing the format.
- `crates/terrane_core/src/world.rs`: `set_block`, `remove_plant`, `flush`, and the in-memory `edits` map and
  `edit_dirty` set.
- `crates/terrane_app/src/worker.rs` `save_world` and the 30-second flush cadence are the app side (see
  `app/window-loop-and-threads.md`).

## Format (TRN5, the one written now)

- Magic `TRN5`, then batches. A batch holds a palette of canonical block names, then chunk records.
- A voxel in a delta is a `u16` index and a `u8` palette slot. A slot of 255 marks a removed plant.
- A record with no bytes removes that chunk's edits.
- A flush appends one batch with only the changed chunks, so its cost follows the edits, not the region size.
- When a file holds many more records than chunks (`COMPACT_SLACK` = 64 spare records), the next flush rewrites it as
  one batch.
- Older formats are read and rewritten on the next flush: `TRN4` (one batch of canonical names), `TRN3` (bare names). `TRN2` (numbers) is no longer read (10 Dec: saves may break). A build older than TRN5 reads a TRN5 file as damaged.
- Damaged files: the readable chunks are used; before the region is first written, its bytes are copied aside
  (`keep_damaged_copy`), so a rewrite cannot erase edits the damage hid.
- Unreadable regions (the file exists but cannot be read) are not written until a later read succeeds.

## Data flow

Edit: `World::set_block` -> `edits[chunk]` (in memory, `Arc<Overrides>`) and `edit_dirty`.
Load: `World::load_edits_for` -> `RegionStore::load_edits` -> stored in `edits`, then `apply_edits` writes the delta over
the unedited chunk when the chunk is first built.
Flush: `World::flush` -> `RegionStore::save_edits` for each dirty chunk -> `flush` appends one batch per dirty region.

## Invariants and gotchas

- Edits are the only thing that makes a chunk differ from its seed. If a change to generation moves terrain, saves of
  old edits can end up in the wrong place. Changing generation clears the gen cache, but does not migrate saves.
- Plants are not blocks in air, so a removed plant is a marker in the delta, not a block change. Its cell's block is not
  read (`World::plant_removed`).
- Coarse levels read saved edits only at their corner voxels (see `world-and-chunks.md`).
- Names, not numbers, go into the file. `BlockIds::UNNAMED` (engine tests only) writes `#<number>`.
- Eviction never writes. Dirty edits stay in memory until `flush`. A crash between flushes loses only what changed since
  the last flush. The app flushes every 30 seconds and on quit (`docs/engine/APP_STRUCTURE.md`).
- A failed write keeps the chunks marked as changed, so the next flush tries again.

## Performance mechanisms and toggles

- Appending batches, not rewriting regions (TRN5). `regionbench` measures one changed chunk versus a whole region.
- Regions are kept in memory as maps of encoded deltas (`RegionChunks`), read once.
- `load_edits_in` reads a box of regions for a coarse chunk instead of one lookup per position.

## How to test

- `cargo test --release -p terrane_core`: `tests/edits.rs`, `tests/region_read.rs`, `tests/region_edits_in.rs`,
  `tests/codec.rs`, `tests/shared.rs`.
- `cargo run --release -p terrane_core --bin regionbench -- 3` before and after a change to flush or the format. It
  checks that the saves read back the same after a reopen.
- Format changes need a decision file and a read test for every older format.

## Related decisions

- `memory/decisions/2026/2026-12-03-edit-deltas.md`
- `memory/decisions/2026/2026-12-05-region-trn5.md`, `2026-12-05-region-names-trn4.md`, `2026-12-05-region-palette.md`
- `memory/decisions/2026/2026-12-04-plant-removal-record.md`
- `memory/decisions/2026/2026-12-04-coarse-edits.md`
- Also `docs/game/SAVES.md` (the player file) and `docs/engine/PERFORMANCE.md` (save costs).
