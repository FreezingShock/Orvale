# Performance audit: loading, meshing, shadows, saves

Status: **code-read audit from 30 Nov 2026 (at `c62fa7b`), with the status table brought up to date on 4 Dec 2026
(`main` at `7a5296f`).** Timings now exist for meshing and placement, on the Linux build box (software, no GPU) and,
for two runs, on the PC. Anything marked "not re-checked" was not read again on 4 Dec.

## Status on main, 4 Dec 2026 (read this first)

The findings below are the audit as written on 30 Nov. The table is the current state.

| Item | State now | Where |
| --- | --- | --- |
| 1. Packed quads to the shader | **Open.** Still 6 vertices of 16 bytes per quad, expanded on the mesh threads (`expand`). The quads are packed `u64` in `terrane_core`, so the upload is still about 12 times the packed size. | `terrane_app/src/mesh.rs` `expand`, `VERTEX_BYTES` (16) |
| 2. Stale-chunk check | **Done.** `covered` replaces the scan; checked against the box test. | `worker.rs` `covered` |
| 3. Worker pool | **Done for meshing** (#147, #152). Each batch is prepared on the world thread, then meshed on up to 8 threads (logical cores minus 2, capped at 8: measured on the PC, 13 Dec) from one shared read-only view. Generation runs in parallel too (`World::prepare`). Saves stay on the world thread. **Open:** `prepare` still reads the generated-chunk cache serially. | `mesher.rs`, `World::prepare`, `par.rs` |
| 4. Shadow map | **Done** for light-space snapping (`SHADOW_TEXEL`), culling against the sun box (`chunk_in_light`), redraw only when the key changes (`shadow_key`), and casting from the two finest levels only. **Open:** the box moves in 16-texel steps (2.34 blocks), so the map is redrawn each time it steps while walking. The 4096 size is unchecked on the PC. | `render/shadow.rs`, `render/draw.rs` |
| 5. Saves | **Part 1 done:** flush every 30 s and on quit (`worker.rs`). A failed edit write keeps the edit marked as changed: `World::flush` returns before it clears the flag. **Part 2 done:** `RegionStore::flush` appends the changed chunks to the region file as a batch (`TRN5`), and rewrites it whole only to compact (see Write cost). Not re-checked: whether the in-memory region maps are ever dropped. | `worker.rs`, `world.rs` `flush`, `region.rs` `flush` |
| 6. Column cache | **Done in part.** The cap is 2,048 sets (`COLUMN_CACHE_SETS`), still cleared when full. The tree-column cache is 16 shards (`TREE_SHARDS`, #154), so threads do not queue on one lock. The per-tree-cell `column` calls remain. | `gen.rs` |
| 7. Smaller items | **Seam walls done** (`open_faces` in `lod.rs`, only at level boundaries). **Buffer pool done** (`pool.rs`: one buffer shared by many chunks). **Open:** `to_dense()` is still called per chunk in `World::padded`. #162 made `to_dense` and the water faces faster without changing output. The visibility-mask pass count: not re-checked. | `lod.rs`, `pool.rs`, `world.rs` |

## Measured since the audit (4 Dec 2026)

- **Parallel meshing** (#147, #152, #154, #162). Seed 7, 2,744 chunks (the #152 view), Linux box with 4 cores,
  generate and mesh, no GPU: 1 thread 2.73 s, 2 threads 1.41 s, 4 threads 0.81 s. An earlier run (view radius 6,
  5 levels, 3,056 chunks, 4 cores): 1 thread 3.07 s, 2 threads 1.71 s, 4 threads 0.89 s, about 3.5 times faster. Warm
  cache: 1.08 s on 1 thread, 0.34 s on 4. The face checksum was the same at every thread count.
- **PC, thread scaling.** The PC has 24 logical cores. Before #154 a `parbench` run gave a total of 272 ms at 22 threads.
  13 Dec 2026, after #1332 (column stacks per thread): parbench total 3.74 s on 1 thread, 1.30 s on 4, 0.75 s on 8,
  0.67 s on 16, 0.71 s on 22. A new world at view 12 cleared in 9.9 s on 8 threads (peak 1,219 MB) and 10.7 s on 16
  (2,076 MB), so the cap is 8 (`memory/decisions/2026-12-13-thread-cap-8.md`).
- **Placement** (#151, #155). About 6.5 microseconds per chunk before clumped grass, 6.9 after (`placebench`, Linux box).
- **Bit-identical speedups** (#162): `to_dense`, water faces and the noise sampler. Output checked on seeds 7, 2026 and 1
  with a digest over every chunk's blocks and every quad, in order.
- **Frame time, plant presets (PC).** Before the frame-log split (#160), the plant presets gave p99 of 215 to 250 ms. After
  #155 they gave p99 of 226 to 240 ms, with triangle counts swinging between windows (0.04M to 0.44M). That probably
  caught chunk streaming. The settled rerun is pending.

## How to measure

- **Meshing and generation, batch pipeline** (`terrane_core` bin, std only):
  `cargo run --release -p terrane_core --bin parbench -- 7 1,2,4,6,8,12,16,24`.
  The first argument is the seed, the second the thread counts (default `1,2,4,6,8,12,16,24`). It times the core
  batch pipeline at each count and checks every run gives the same faces. Expand, water and collision are not timed.
- **Whole-view counts** (`terrane_core` bin): `cargo run --release -p terrane_core --bin bench -- 7`. Prints the quads
  of each list (solid, cutout, inner, shell, glass, water) and the vertices and MiB for the view.
- **Placement** (`orvale` bin): `cargo run --release -p orvale_core --bin placebench`.
- **Thread count for the app:** `TERRANE_MESH_THREADS=<n>`.
- **Frame log** (`terrane_app`): `TERRANE_FRAME_LOG=<file>` writes one line per window. Add
  `TERRANE_FRAME_LOG_SETTLED=1` to write nothing until the first quiet window (`quiet=1`: no world messages, no chunk
  change, no pending plant uploads). Add `TERRANE_GPU_TIME=1` for GPU pass timing (on Windows, `set TERRANE_GPU_TIME=1`
  first). On the PC, a settled run of a plant preset:
  `TERRANE_FRAME_LOG=frames.log TERRANE_FRAME_LOG_SETTLED=1 TERRANE_GPU_TIME=1`.
  Each line ends with `cpu_p99`, `cpu_max`, `recv_max`, `pump_max`, `submit_max`, `acquire_max`, `present_max`, `msgs`,
  `props_pending` and `quiet`. Read `cpu_max` with high `recv_max` or `pump_max` as main-thread streaming. High
  `present_max` or `submit_max` with a low `cpu_max` is the GPU, the driver or vsync.
- **`TERRANE_CAPTURE_HOLD=<seconds>`** (on main since #163) holds each capture pose that long after the world
  answers, drawing every frame without a resync, so the settle gate can fire. Use it with `TERRANE_CAPTURE_NOIMAGE`
  for a timing run. Without it, `TERRANE_FRAME_LOG_SETTLED=1` still waits for a quiet window.

## Language check

- All first-party code is Rust. The tree contains `.rs`, `.wgsl`, batch/shell scripts and HTML
  mockups. No `.c`, `.cc`, `.cpp`, `.h`, `.hpp`, `.mm`, `.m` or other foreign source is tracked.
- Third-party crates are pinned in `Cargo.lock` (386 packages, 4 Dec). Some of them have build scripts that
  compile C (`cc` is in the lock). That is a transitive detail, not C++ in this repo.
  To list exactly which crates build C, run `cargo tree -i cc` on the PC. Not run.
- `terrane_core` has no dependencies, as required. The direct dependencies of `terrane_app` are `wgpu` 24.0, `winit` 0.30,
  `pollster` 0.4, `glam` 0.29, `bytemuck` 1, `egui` 0.31.1 and `png` 0.18.1, plus the workspace crates.

## The pipeline on main (4 Dec 2026)

1. **World thread** (`worker.rs`). It follows the camera, selects chunks by level (`lod::select`, five levels, view
   distance 6), and works through them in batches. A batch holds at least 32 chunks and 8 per thread (`mesher::batch_size`).
2. **Prepare** (`World::prepare`, world thread): saved edits, the generated-chunk cache (serial), then generation for the
   misses (parallel). The edits and generated chunks stay in memory for the batch.
3. **Mesh** (`mesher::build`, `threads()` threads): each chunk is meshed from one shared read-only view (`World::shared`).
   The greedy mesh, occlusion, expansion to 16-byte vertices, water, glass, lanterns, the collision bits and the plants
   are built per chunk. Results come back in batch order.
4. **Send**: `Msg::Solid` (finest level), then `Msg::Props` (finest level), then `Msg::Mesh`.
5. **Render thread**: drains up to 48 messages a frame, puts chunks into shared pages (`pool.rs`), and queues plant uploads
   (`PropLayer::pump`, 1.5 ms a frame).
6. **Shadows**: a 4096 x 4096 depth map from the two finest levels, drawn only when the snapped sun box or a caster changes.

## Findings, ranked by expected payoff

Each has the file and the reason. "Expected" is a reading of the code, not a measurement. Status lines were added on 4 Dec.

### 1. Vertex data is 12x larger than it needs to be (renderer, `expand`)

- `expand` writes 6 vertices per quad. `Vertex` is 16 bytes (`pos: [f32; 3]` + `color: [u8; 4]`), so
  one quad costs **96 bytes** of VRAM, upload and CPU time. The packed quad is **8 bytes** (`u64`).
- Fix: upload the packed `u64` quads as a storage buffer (or a 2-word vertex attribute) and expand
  in the vertex shader. Draw each chunk with `draw(0..6, 0..quad_count)`, using the instance index to
  read the quad. This removes the CPU `expand` pass and the 12x upload. Same shader outputs, so the
  look does not change.
- Cost: a shader change and a bind-group change in `terrane_app` only. No engine API change.
- **Status (4 Dec): open.**

### 2. The stale-chunk check is O(stale x queue) on every loop (world thread, `worker`)

- The old `stale.retain(|s| queue.iter().any(|q| overlaps(s, q)))` ran once per loop iteration. The
  check is now `covered`, against the queued positions per level. Checked against the box test.
- **Status (4 Dec): done.**

### 3. Meshing and generation use one core (world thread)

- `i7-13700` has 16 cores and 24 threads (the audit's machine). Generation is a pure function of
  `(seed, ChunkPos)`, so chunks can be generated and meshed in parallel.
- Built as batches on several threads, from one shared prepared view (`mesher.rs`, `par.rs`). Threads = logical cores
  minus 2, clamped to 1..16. The save and the disk cache stay on the world thread.
- **Status (4 Dec): done for meshing.** Measured numbers are above. Cache reads are still serial.

### 4. Shadow map: no texel snapping, no culling, redrawn every frame (`main.rs`, `shader.wgsl`)

- **Shimmer (correctness of look).** The original snapped the shadow area to 16-block world steps, and the texel grid
  slid in light space. Now the camera is snapped in the sun's frame to 16-texel steps (`shadow_matrix`), so texel edges stay
  put.
- **Culling.** Done: `chunk_in_light` drops chunks outside the sun box.
- **Caching.** Done: the map is redrawn only when the key changes (`shadow_key`, `render/draw.rs`).
- **Memory.** `4096^2` `Depth32Float` is 64 MB of VRAM. The size is unchecked on the PC.
- **Status (4 Dec): done, except the redraw cadence (2.34-block steps) and the size.**

### 5. Saves: edits reach disk only on quit, and the region files are rewritten whole (`region.rs`, `world.rs`)

- **Correctness.** Done in part: `World::flush` runs every 30 s and on quit (`worker.rs`). A failed write keeps the edit
  marked as changed, so it is retried.
- **Write cost.** Done (`TRN5`, `region.rs`). A flush appends one batch with the changed chunks, so a one-chunk change
  writes about 800 bytes instead of the 311 KB region, and the file is written whole again once it holds more than twice
  its chunks. Measured with `regionbench` (decision `memory/decisions/2026/2026-12-05-region-trn5.md`).
- **Compression.** The whole-chunk codec is run-length coded over the packed indices. The region files hold per-chunk
  edit deltas, not compressed chunks. No compression crate is in the tree.
- **Load cost.** A region file is read whole and parsed on first touch, on the world thread.
- **Status (4 Dec): part 1 done; part 2 open.**

### 6. Column cache thrashes (generation, `gen.rs`)

- `Generator::columns` clears the whole cache when it passes the cap. The view has 169 columns per level (13 x 13)
  across 5 levels, about 845 sets. The cap is now 2,048 sets (`COLUMN_CACHE_SETS`), about 24 MB at the cap. It still
  clears everything when full.
- `plant_trees` calls `terrain.column` once per tree-candidate cell, and each call recomputes `height`. The tree-column
  cache (`tree_column`) is now sharded into 16 maps (`TREE_SHARDS`, #154). The repeated `height` calls remain.
- **Status (4 Dec): done in part.**

### 7. Smaller items

- `mesh_padded` computes the visibility mask for both sides of each axis in two separate passes. Not re-checked.
- `padded` calls `to_dense()` (32 KB allocation) per chunk. #162 made it faster, not allocation-free. Still open.
- `mesh_open` emitted side walls on all four sides between two chunks at the same level. Done: `open_faces` opens a
  side only at a level boundary.
- `create_buffer_init` allocated a fresh vertex buffer per chunk. Done: `pool.rs` shares buffers across chunks in pages.
- **Status (4 Dec): seam walls done; buffer pool done; `to_dense` open; mask pass count not re-checked.**

## Suggested order

1. **Timing harness.** Done: `bench`, `parbench`, `placebench`, and the frame log.
2. Item 2 (stale check). Done.
3. Item 1 (packed quads through the vertex shader). Open. The largest memory and upload win left, with no look change.
4. Item 5 part 1 (flush on a timer). Done.
5. Item 3 (worker pool). Done for meshing. Open: the serial cache read in `prepare`.
6. Item 4 (light-space snapping, culling, caching). Done, except the redraw cadence and the size.
7. Items 5 part 2 and 6 as their own PRs. Open.

## What is owned by whom

Each item touches files another thread may own. This audit does not change any of them.

- Since the split (3 Dec), item 1 is in `terrane_app/src/mesh.rs`, `pool.rs` and `shader.wgsl`. The shadow work is in
  `render/shadow.rs` and `render/draw.rs`. The worker and batching are in `worker.rs` and `mesher.rs`.
- Items 5 and 6 are in `terrane_core` (`region.rs`, `world.rs`, `gen.rs`). The terrain thread may edit `gen.rs`.
- Item 7's second bullet changes the seam behaviour in `world.rs`. That belongs to the seams thread.

## Not verified

- No timing has been taken on the PC GPU since #160. The PC's thread scaling (22 to 24 threads) is pending a rerun after #154.
- The shimmer in item 4 was a reading of the texel arithmetic. The light-space snap is in the code; it has not been checked on screen.
- Whether any third-party crate in `Cargo.lock` compiles C was not checked with `cargo tree`.
