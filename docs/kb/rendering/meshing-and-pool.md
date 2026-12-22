# Meshing, the mesh threads, and vertex pages

## Purpose

Turn a chunk's blocks into the fewest quads that draw it, on several threads, and store the result in shared GPU buffers
so a frame needs few draw calls. Core side: the greedy mesher in `terrane_core`. App side: batching, expanding quads to
triangles, and pooling buffers.

## Key files and entry points

Engine core (`crates/terrane_core/src/`):
- `mesh.rs`: `Mesh` (the output: `quads` (solid), `cutout` (leaves), `inner` (leaf faces that see leaves), `glass`,
  `water`, `water_corners`, `water_depths`, `lamps`, `faces`). `mesh_padded_opts(p, depth, inner_leaves)` is the entry
  point for a padded chunk (`P` = 34 = chunk plus one cell each side). `greedy` merges rectangles. `ao` computes ambient
  occlusion. `water_quads` and `corner_counts` handle the water surface. `occludes` says which blocks hide a neighbour's face.
- `mesh.rs` packing: one `u64` per quad. Bits: x 0-5, y 6-11, z 12-17, width-1 18-22, height-1 23-27, face 28-30,
  block 32-39. Water adds depth bits 40-47. Solid, leaf and inner quads add ambient occlusion bits 48-55 (`pack`).
- `fine.rs` and `terrane_props` are the prop path; see `props-grass-leaves.md`.

Engine app side (`crates/terrane_app/src/`):
- `mesher.rs`: `batch_size(threads)` (at least 32, and 8 per thread), `threads()` (logical cores minus 2, clamped to 1 to
  16; `TERRANE_MESH_THREADS` overrides), `build` (a batch), `build_one` (one chunk: mesh, expand, water, glass, lamps,
  collision bits, plants). `Built` is one finished chunk.
- `worker.rs`: the world thread. `start_world`, the worker loop, `send_batch`, the edit functions, `covered` (stale-chunk
  test). `Cmd` in, `Msg` out (see `app/window-loop-and-threads.md`).
- `mesh.rs` (app): `Vertex` (16 bytes: `pos: [f32; 3]`, `color: [u8; 4]`; alpha holds face bits 0-2, leaf mode bits 3-5,
  occlusion bits 6-7) and `expand`, which turns packed quads into six vertices each, split along the darker diagonal.
  Leaf modes are `LEAF_HOLES` 1, `LEAF_INNER` 2, bushy shell 3, sparser outer shell 4 (read by `fs_leaf` in `shader.wgsl`).
- `pool.rs`: pooled geometry. `VERTEX_BYTES` 16, `RECORD_BYTES` 48, `PAGE_VERTICES` = 2^21, `PAGE_SLOTS` = 4096. `Page`
  (one vertex buffer shared by many chunks), `RangeAlloc` (first-fit ranges inside a page), `SlotAlloc` (record slots),
  `Pool::insert`, `remove`, `clear`, `write_order`, `draw_indirect`, `draw_visible`, `triangles`. A chunk's range is
  `Ranges`: opaque first (`OPAQUE` 0), then leaves (`LEAVES` 1).

## Data flow

Padded chunk (`World::padded`, the chunk plus one-cell border from neighbours) -> `mesh_padded_opts` -> `Mesh`
-> `build_one` (also water, glass, lamps, collision bits and plants for finest chunks) -> `Built`
-> `Msg::Mesh` to the UI -> `expand` to vertices -> `Pool::insert` writes into a page and a record.
A `Msg::Drop` frees the chunk's ranges and slot.

## Invariants and gotchas

- The mesher reads only the padded chunk. A face whose neighbour is at another level must be walled with the `open` flags
  (see `lod-and-culling.md`), or it shows a seam.
- Water is meshed apart from solid blocks. Solid faces are kept where they meet water, so the seabed shows through.
- Leaves merge only with the same leaf block (`class_of`, `class_rows`). Glass is not a leaf.
- Mesh threads read a `Shared` view and never the `World`. Results return in batch order.
- A batch is prepared on the world thread first (`World::prepare`), so meshing threads never generate.
- Changing the vertex layout means changing `expand`, `pool.rs` constants, and the WGSL together. The `assert!` on
  `Vertex` size guards the first of these.
- Level 0 chunks also build collision bits (`player::Bits`), which other chunks do not (see `player-camera-picking.md`).

## Performance mechanisms and toggles

- Greedy meshing: neighbouring faces of one block merge into one rectangle.
- Ambient occlusion computed in the mesher (`ao`), so the shader does no per-vertex work for it.
- Batches on several threads (`mesher::threads`: fewer in play than on a loading screen; `TERRANE_PLAY_THREADS`, `TERRANE_MESH_THREADS`). Measure with `parbench`.
- Pages: one buffer many chunks share, so a frame issues one multi-draw per page and kind, not one per chunk.
- Vertices are 16 bytes, asserted at compile time in `mesh.rs`.
- `TERRANE_CAPTURE_HOLD` and `TERRANE_FRAME_LOG` (see `capture-and-profiling.md`) show the cost of meshing per frame.

## How to test

- `cargo test --release -p terrane_core`: the mesher unit tests in `mesh.rs` (water depths, leaves, areas; find them with
  `grep -n "#\[test\]" crates/terrane_core/src/mesh.rs`), `tests/shared.rs`, `tests/water_levels.rs`.
- `cargo run --release -p terrane_core --bin parbench -- 7`: the batched build, per thread count.
- `cargo run --release -p terrane_core --bin cullcount -- 7`: faces drawn per view, and how many face away (cost check).
- App: `cargo test --release -p terrane_app` covers `pool.rs` and `mesh.rs` unit tests (inferred from their
  `#[cfg(test)]` blocks; check before relying on it).

## Related decisions

- `memory/decisions/2026/2026-12-04-parallel-batch-mesh.md`, `2026-12-04-mesh-thread-scale.md`
- `memory/decisions/2026/2026-12-04-smooth-lighting.md`
- `memory/decisions/2026/2026-11-30-coarse-first-build-order.md`
- `docs/engine/PERFORMANCE.md`, findings 1 and 3 (vertex size, one core). Finding 1 describes the older, larger layout.
