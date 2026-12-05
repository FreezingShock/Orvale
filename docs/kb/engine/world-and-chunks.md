# World and chunks (`terrane_core`)

## Purpose

The world as the rest of the engine sees it. Ask for any block or chunk and you get it from memory, from the saves, from
the generated-chunk cache, or from the generator. Memory stays under a byte budget by dropping the least recently used
chunks. Player edits are kept as deltas over the generated chunk, never as whole chunks.

## Key files and entry points

- `crates/terrane_core/src/lib.rs`: `CS` (32, blocks per chunk edge), `SEA` (47), `WORLD_CHUNKS_Y` (10), `ChunkPos`
  (`lod`, `x`, `y`, `z`; `cell()` and `origin()`).
- `crates/terrane_core/src/chunk.rs`: `Chunk`. A palette of block ids plus bit-packed indices. Palette width is 0, 1, 2,
  4 or 8 bits per block (`bits_for`). Entry points: `uniform`, `from_dense`, `get`, `set`, `to_dense`, `bytes`, and `idx`.
- `crates/terrane_core/src/world.rs`: `World` (owns the slots, the budget, the edits, the optional region store and the
  gen cache). Entry points: `new` and `with_plan`, `with_gen_cache`, `chunk`, `get_block`, `set_block`, `remove_plant`,
  `plant_removed`, `surface_y`, `prepare` (batch: load edits, read cache or generate, in parallel), `shared` and
  `shared_for` (read-only views), `padded`, `mesh`, `mesh_seams`, `flush`.
- `crates/terrane_core/src/world.rs` `Shared`: a read-only snapshot of the chunks and edits a batch reads. It does not
  borrow the `World`, so mesh threads read it while the world thread prepares the next batch.
- `crates/terrane_core/src/edit.rs`: `Overrides`, the per-chunk delta (see `saves.md`).
- `crates/terrane_core/src/coord.rs` is not part of this path (it is the typed-coordinate parser for commands).

## Data flow

1. The world thread asks for chunks (`prepare`). For each position not in memory: load its edits from the region store
   (`load_edits_for`), then take the unedited chunk from the gen cache (`GenCache::get`) or from `Generator::generate`.
   Generated chunks are written to the cache at once, with their column set.
2. Edits are written over the unedited chunk (`apply_edits`). Coarse chunks take only the edits on their corner voxels
   (`apply_coarse_edits`, `coarse_overlay`). This is a known limit; see gotchas.
3. The chunk goes into `slots` with a `tick` (LRU). Memory accounting: `bytes += chunk.bytes() + 64`. Over budget,
   `evict(keep)` drops the oldest slots. Eviction never writes: edits already live in memory (`edits`) and in `edit_dirty`.
4. Readers mesh from `Shared`, not from `World`. `Shared::padded` builds the chunk plus a one-cell border from its six
   neighbours (`padding_positions` says which ones). A face marked open in `open` is treated as empty, so the mesh gets a
   wall there (used at level boundaries; see `lod-and-culling.md`).
5. `set_block` writes the block into the slot and into `edits`, and marks the chunk dirty. `flush` saves dirty edits to
   the region store and the gen cache.

## Invariants and gotchas

- Chunks are 32 blocks. A test that places a chunk by hand must use `CS` (`docs/pitfalls/engine-world-lod-player.md`).
- Generation must never read a neighbour chunk. The generator is a pure function of seed and position. `prepare` exists
  so that readers taking `&self` see fully built chunks, not so that neighbours can be read during generation.
- The gen cache holds unedited chunks only. Edits are applied after the cache read, so the cache never stores an edit.
- `Stats` counts `generated`, `cached`, `loaded` (chunks with edits), `hits`, `evicted` and `saved`. Use these to tell
  whether a slow load was generation or cache misses.
- `Shared` clones `Arc`s of chunks, so a batch's view is cheap to take and stays valid after the world changes.
- Edits show at coarse levels only at the corner voxel the coarse cell samples. An edit away from the corner is invisible
  at level 1 and above, and a coarse chunk already on screen is not recut when an edit lands in it (`docs/pitfalls/engine-world-lod-player.md`).
- Chunks never generate below y = 0 or above `WORLD_CHUNKS_Y` (10) chunks at full detail (doc comment on `WORLD_CHUNKS_Y`
  in `lib.rs`). Do not assume a chunk exists below y = 0.

## Performance mechanisms and toggles

- Batch preparation: `prepare(positions, threads)` generates missing chunks on the shared `par` pool. Cache reads stay on
  one thread because the cache is one file with one writer (see the comment in `prepare`).
- Memory budget: `World::budget` in bytes. The app sets it from the Memory setting (`TERRANE_MEMORY_MB`, see
  `app/window-loop-and-threads.md` and `tooling/ci-tools-and-env.md`).
- `Stats` is shown in the F3 readout (see `app/hud-pack-readout.md`).
- Benchmarks: `bench` (generate and mesh the view), `parbench` (the batched build the app runs), `cachebench` (cold versus
  warm cache) in `crates/terrane_core/src/bin/`.

## How to test

- `cargo test --release -p terrane_core`. The core tests that touch this file: `tests/core.rs`, `tests/shared.rs`,
  `tests/load_order.rs`, `tests/edits.rs`, `tests/region_edits_in.rs`.
- `cargo run --release -p terrane_core --bin bench -- 7` and `--bin parbench` before and after a change to chunk
  handling. Write the seed and core count down.
- A change that must not change the world: compare `cargo run --release -p orvale_core --bin digest` before and after.

## Related decisions

- `memory/decisions/2026/2026-12-03-edit-deltas.md`: saves hold player edits as a delta over the seed.
- `memory/decisions/2026/2026-12-04-coarse-edits.md`: saved edits show at coarse levels on their corner voxels.
- `memory/decisions/2026/2026-12-04-plant-removal-record.md`: removed plants are a marker in the chunk's edit delta.
- Read also `docs/engine/ENGINE_NOTES.md` and `docs/engine/PERFORMANCE.md`.
