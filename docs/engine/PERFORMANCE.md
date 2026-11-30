# Performance audit: loading, meshing, shadows, saves

Status: **code-read audit, nothing measured.** No timings were taken in this pass. Every claim below
comes from reading the source at `c62fa7b` (origin/main at the time). The first task in the list
below is to add a timing harness so the ranking can be checked against numbers.

## Status on main, 30 Nov 2026 (read this first)

Checked against `origin/main` at `5d84734` (PR #38). The body below was written at `c62fa7b`, and several
items have since been fixed. The body is kept as history; the list here is the current state.
Full audit with ranking and proposed threads: `docs/AUDIT_2026-11.md`.

| Item | State now | Where |
| --- | --- | --- |
| 1. Packed quads to the shader | **Open.** Still 6 vertices of 16 bytes per quad (`expand`). Bench: 83 MiB for the seed 7 view | `main.rs` `expand`; audit finding 1 |
| 2. Stale-chunk check | **Done.** `covered` replaces the scan; checked against the box test | `main.rs` `covered` |
| 3. Worker pool | **Open.** One world thread does generation, meshing and water | `main.rs` `worker`; audit finding 2 |
| 4. Shadow map | **Mostly done.** Light-space snapping, culling against the sun box and redraw on key change are in. **Open:** the key steps every 2.34 blocks, so the map is redrawn about 15 times a second while walking; the 4096 size is unchecked on the PC | `shadow_matrix`, `chunk_in_light`, `shadow_key`; audit finding 8 |
| 5. Saves | **Part 1 done:** flush every 30 s and on quit. **Part 2 open:** whole-file rewrite. **New:** a failed write drops the dirty flag, so the edit is never retried; and edits do not reach levels 1 and up | `main.rs` worker; `world.rs` `flush`, `ensure`; audit findings 5, 6 |
| 6. Column cache | **Cap raised to 2,048 sets.** Still clears everything when full. Tree candidate columns are cached (`tree_column`) | `gen.rs` `columns`; audit finding 9 |
| 7. Smaller items | **Seam walls done** (`open_faces`, only at level boundaries). Buffer pool and `to_dense` per chunk still open. Not checked: the two-pass visibility mask | `lod.rs`, `world.rs` `padded` |

Also new since the body was written: two fine-voxel draw paths exist (`water.rs` on the CPU, `terrane_props`
unused), and the three WGSL files repeat the sky, fog and shadow code. See audit finding 7.

## Language check

- All first-party code is Rust. The tree contains `.rs`, `.wgsl`, batch/shell scripts and HTML
  mockups. No `.c`, `.cc`, `.cpp`, `.h`, `.hpp`, `.mm`, `.m` or other foreign source is tracked.
- Third-party crates are pinned in `Cargo.lock` (244 packages). Some of them have build scripts that
  compile C (for example through the `cc` crate). That is a transitive detail, not C++ in this repo.
  To list exactly which crates build C, run `cargo tree -i cc` on the PC. Not run in this audit.
- `terrane_core` has no dependencies, as required. The only direct dependencies are in `terrane_app`:
  `wgpu` 24, `winit` 0.30, `pollster` 0.4, `glam` 0.29, `bytemuck` 1.

## How the current pipeline runs

1. **One world thread** (`terrane_app/src/main.rs`, `worker`) owns the `World`. It builds the
   level-of-detail selection, sorts the queue by distance, and meshes **12 chunks per loop
   iteration**, one after another. Nothing else in the code uses more than one core for generation
   or meshing.
2. Each mesh is `World::mesh_open` → `padded` → `mesh_padded` (greedy), then `expand` turns the packed
   quads into 6 vertices per quad on the same thread.
3. The render thread drains up to 48 messages per frame and calls `create_buffer_init` per chunk.
4. Shadows: a 4096×4096 depth map, drawn every frame from every chunk with `lod <= 1`.

## Findings, ranked by expected payoff

Each has the file and the reason. "Expected" is a reading of the code, not a measurement.

### 1. Vertex data is 12× larger than it needs to be (renderer, `expand`)

- `expand` writes 6 vertices per quad. `Vertex` is 16 bytes (`pos: [f32; 3]` + `color: [u8; 4]`), so
  one quad costs **96 bytes** of VRAM, upload and CPU time. The packed quad is **8 bytes** (`u64`).
- Fix: upload the packed `u64` quads as a storage buffer (or a 2-word vertex attribute) and expand
  in the vertex shader. Draw each chunk with `draw(0..6, 0..quad_count)`, using the instance index to
  read the quad. This removes the CPU `expand` pass and the 12× upload. Same shader outputs, so the
  look does not change.
- Cost: a shader change and a bind-group change in `terrane_app` only. No engine API change.

### 2. The stale-chunk check is O(stale × queue) on every loop (world thread, `worker`)

- `stale.retain(|s| queue.iter().any(|q| overlaps(s, q)))` runs once per loop iteration, and the loop
  runs once per 12 meshes. With a few thousand queued chunks and hundreds of stale ones, one
  iteration can do millions of box tests, which starves the meshing it is supposed to serve.
- Fix: build a `HashSet<ChunkPos>` of queued positions per level once per `dirty` rebuild, and test
  each stale chunk against the cells it covers at each queued level, or run the check only when the
  queue changed. Either keeps the work near-linear.

### 3. Meshing and generation use one core (world thread)

- `i7-13700` has 16 cores and 24 threads. The world thread is one of them.
- Generation is a pure function of `(seed, ChunkPos)`, and the code already states that generation
  does not depend on load order. That makes chunks safe to generate and mesh in parallel.
- Fix: a small pool (4 to 6 threads, `std::thread` in `terrane_app`, no new crate needed). Each worker
  holds its own `Generator` (cheap: an `Arc<WorldPlan>` and its own column cache). A single I/O
  thread owns the `RegionStore`, so the disk stays single-writer.
- This is the largest single gain once item 2 is done. It is not measured.

### 4. Shadow map: no texel snapping, no culling, redrawn every frame (`main.rs`, `shader.wgsl`)

- **Shimmer (correctness of look).** The shadow area is snapped to 16-block steps in *world* space
  (`centre = floor(pos / 16) * 16`). The light's view is tilted (`SUN` is not axis-aligned), so the
  shadow texel grid moves in light space as the camera moves. The texel size is
  `600 / 4096 = 0.146` blocks, and 16 is not a whole number of texels, so the grid slides continuously.
  Fix: snap in **light space**. Transform the centre into the light's view, round it to a whole texel,
  and transform back. Or pick `SHADOW_REACH` so the texel is a power-of-two fraction of a block
  (for example reach 256 gives `512 / 4096 = 0.125` blocks, and 1 block = 8 texels), then snap to 1
  block in light space.
- **Culling.** The shadow pass draws every `lod <= 1` chunk in memory, including ones well outside
  `SHADOW_REACH`. Fix: skip chunks whose AABB lies outside the light's orthographic box. The CPU test
  is a few comparisons per chunk.
- **Caching.** Rebuild the shadow map only when the snapped light centre changes or the set of shadow
  chunks changes, not every frame. The sun does not move in the current code.
- **Memory.** `4096²` `Depth32Float` is 64 MB of VRAM. Once snapping is fixed, 2048 may look the same
  at 16 MB. Check on the PC before changing the size.

### 5. Saves: edits reach disk only on quit, and the region files are rewritten whole (`region.rs`, `world.rs`)

- **Correctness.** `World::flush` is called only from `Cmd::Quit` (and in the `worldmap` tool). Evicting a
  dirty chunk calls `RegionStore::save`, which only inserts into an in-memory map. **So a player's
  edits are not written to disk until the window closes.** A crash or a kill loses every edit of the
  session. Also, the in-memory region maps are never dropped, so RAM grows with the edits.
  Fix: flush dirty regions on a timer (for example every 30 s) on the I/O thread, and on each
  eviction of a dirty chunk.
- **Write cost.** `flush` rewrites the whole 16³-chunk region file for any change inside it. Fix: an
  append-only log per region with a small index, or a sector table (fixed 4 KB sectors with an offset
  table, as Minecraft's anvil format does). Writes then cost the changed chunks, not the region.
- **Compression.** The encoder is run-length coding over the packed `u64` index words. Those words
  hold varied indices, so RLE only helps on uniform runs (all air or all stone). Compression needs
  either a hand-written codec inside `terrane_core` (no dependency allowed) or a crate in
  `terrane_app` behind a trait. Decide that before choosing a codec.
- **Load cost.** A region file is read whole and parsed on first touch, on the world thread. That is
  acceptable at 16³ chunks per file, but it blocks the world thread once per region.

### 6. Column cache thrashes (generation, `gen.rs`)

- `Generator::columns` clears the whole cache when it passes 512 entries. The view has 169 columns
  per level (13×13) across 5 levels, so the working set is about 845 entries and the cache clears
  during normal movement.
- Fix: raise the cap to about 2048 (each entry is 1,024 `Column` values, about 12 KB, so roughly
  24 MB at the cap), or use an LRU. The cache is keyed by `(lod, cx, cz)`, so the working set is
  bounded by the view and stays deterministic.
- `plant_trees` calls `terrain.column` once per tree-candidate cell (about 49 per chunk at lod 0),
  and each call recomputes `height`, which runs many noise calls. Fix: read the heights from the
  already-computed `hs` grid, or cache per 7×7 cell. Same output, fewer noise calls.

### 7. Smaller items

- `mesh_padded` computes the visibility mask for both sides of each axis in two separate passes.
  One pass per axis would halve the mask work. Small gain.
- `padded` calls `to_dense()` (32 KB allocation) per chunk and `mesh_open` emits side walls on all four
  sides even between two chunks at the same level. The walls are needed at a level boundary, not
  inside one. The seams owner should open a side only where the neighbour's level differs. That also
  removes redundant faces.
- `create_buffer_init` allocates a fresh vertex buffer per chunk. A pool of reusable buffers, sized to
  the largest chunk, would avoid the allocation churn. Lower priority than item 1, which shrinks the
  buffers.

## Suggested order

1. **Timing harness first.** A `bin` in `terrane_core` (std only: `Instant`) that times `generate`,
   `mesh_open` and a full `World` pass over the view for a fixed seed, printing chunks per second.
   Without it the ranking above is a reading, not a fact.
2. Item 2 (stale check). Small, safe, removes a clear stall.
3. Item 1 (packed quads through the vertex shader). Large memory and upload win, no look change.
4. Item 5 part 1 (flush on a timer). A correctness fix, so it should not wait for the perf work.
5. Item 3 (worker pool). Largest CPU win, after items 1 and 2 are in.
6. Item 4 (light-space snapping, culling, caching). Fixes shimmer and saves GPU time.
7. Items 5 part 2 and 6 as their own PRs.

## What is owned by whom

Each item touches files another thread may own. This audit does not change any of them.

- Items 1, 4 and the worker part of 2 and 3 are in `crates/terrane_app/src/main.rs` and
  `shader.wgsl`. The shadows and seams threads are likely to edit the same file.
- Items 5 and 6 are in `terrane_core` (`region.rs`, `world.rs`, `gen.rs`). The terrain thread may edit
  `gen.rs`.
- Item 7's second bullet changes the seam behaviour in `world.rs`. That belongs to the seams thread.

## Not verified

- No timings. The ranking is from reading the code.
- The shimmer claim in item 4 is from the arithmetic of the texel grid, not from watching it on screen.
- Whether any third-party crate in `Cargo.lock` compiles C (item in "Language check") was not checked
  with `cargo tree`.
