# Level of detail, streaming and culling

## Purpose

Show the world out to a long distance without building every block at full detail. Level 0 is full detail near the
camera; each level out doubles the cell size and covers twice the distance, for about the same number of chunks per ring.
Culling then drops chunks the camera cannot see. Both decide what the world thread builds and what the renderer draws.

## Key files and entry points

Engine (`crates/terrane_core/src/lod.rs`):
- `MIN_RADIUS` = 6 (chunks). A smaller setting is raised to this, because a band narrower than 6 can draw a fragment twice
  or not at all when crossfading.
- `select(cam, radius, levels)`: the chunks to show. Rings are centred on the camera's chunk, snapped to an even chunk
  index at each level (`snapped`), so every ring edge lies on a pair of chunks of the level above. `rings` builds them.
  Vertical extent is `RING_HALF_HEIGHT` = 2 chunks of each level.
- `Hold` (hysteresis): keeps each level's centre until the camera is half a chunk of that level past the ring edge, so a
  jittering camera does not rebuild a whole edge.
- `bounds(centers, radius)` and `Bounds` (`lo`, `hi`, `size`): each ring's footprint in blocks, for the crossfade.
- `keep_masked(bounds, lod, p, t, covered, parent)` (13 Dec 2026): `keep` with what is on screen. A coarse chunk yields
  to the finer ring only where its finer chunk in that octant (`octant`) is drawn; a fine chunk fades across the band
  only where its parent is drawn. The pool works the bits out per chunk (`Pool::cover_mask`: 8 octant bits, a parent
  bit) and packs them in the instance code from bit 21 (`MASK_SHIFT`); `shader.wgsl` (terrain, leaves) and
  `water.wgsl` read them. Because ground can never be left to a level with nothing there, the world thread sends the
  newest ring bounds at once and drops a stale chunk only when the wanted chunks over its ground are sent
  (`worker::ground_drawn`). `TERRANE_COVER=off` gives every chunk `MASK_ALL` and brings back the staging.
  An octant whose finer chunk lies outside the finer ring counts as covered (`Pool::set_rings` rewrites those bits when
  the rings move): such an octant is never inside the finer ring, but geometry that reaches past its chunk (coarse
  leaf tufts poking into the chunk above) reads its bit by position, and without this stayed drawn over the finer
  ring's trees.
- `keep(bounds, lod, p, t)`: whether ring `lod` draws fragment `p` at dither threshold `t`. The finer ring keeps its copy
  until `t` passes the fade; the coarser keeps the rest. The finer copy fades out across the band; the coarse copy stays through it, pushed back in depth (`COARSE_PUSH`), and yields only a whole coarse chunk inside the finer ring (12 Dec 2026, `seamscan`). The finer fade ends half a coarse chunk in (`FINE_FADE`, 21 Dec 2026): the gap keeps a grazing ray from losing both copies where the coarse surface sits a block higher. The shaders mirror this.
- `load_order` and `load_order_within` (with `NEAR_BLOCKS` = 208): build the nearest chunks first.
- `open_faces(selected, pos)`: for each face of a chunk, whether the neighbour across it is at another level and so must
  be walled off (`[bool; 6]`, -x, +x, -y, +y, -z, +z).

App (`crates/terrane_app/src/`):
- `cull.rs`: `Frustum` (six planes from the view-projection, `contains_box`, `contains_chunk`). The CPU path.
- `gpu_cull.rs`: `Mode` (from `TERRANE_CULL`), `use_gpu`, `Culler` (a compute pass that writes one indirect draw per chunk
  slot, zero for chunks outside). `gpu_cull.wgsl` is the shader.
- `pool.rs`: `draw_rank` (the draw order, nearest first when `sort_opaque()` is on, else `identity_order`), `write_order`,
  `draw_indirect`, `draw_visible`.
- `render/shadow.rs`: `chunk_in_light`, which chunks can cast into the sun's box (only the two finest levels cast).
- `worker.rs`: the world thread's view. It follows the camera (`Cmd::Camera`, sent when the eye enters a new 16-block
  cell), selects chunks with `lod::select`/`Hold`, and drops chunks that left the view (`Msg::Drop`).

## Data flow

Camera cell -> `Hold::select` -> chunk set -> build the missing ones (`mesher` batches) and drop the others.
Per frame: frustum (CPU or GPU) -> draw list per page -> multi-draw indirect. Fragments near a ring edge are chosen by
`keep` with a per-pixel dither threshold. `lod.rs` says the WGSL mirrors `keep`, so the shader copy is the one that draws.

## Invariants and gotchas

- The view is 14 by 6 by 14 chunks, not 13 by 5 by 13: inclusive loops in `select` draw one extra chunk on the + side and
  up (`docs/pitfalls/engine-world-lod-player.md`). Fix the loop or the comment on purpose, on both sides.
- The crossfade is in the shaders as well as in `keep`. Change one, change the other (`keep` says so).
- Leaves are not crossfaded (decision 2026-12-04). Diagnostic off switch: `TERRANE_CROSSFADE=off`.
- Culling is frustum only. Hi-Z occlusion was removed (decision 2026-12-01). Cave connectivity culling is not built, and
  measured to hide nothing on the current generator (`docs/pitfalls/engine-world-lod-player.md`).
- Metal ignores the multi-draw GPU path, so the CPU frustum path runs there.
- A coarse chunk already on screen is not re-cut when an edit lands in it (see `engine/saves.md`).
- Far levels draw a leaf carpet per forest column, not every tree (see `engine/worldgen.md`).

## Performance mechanisms and toggles

- Level of detail: `select` gives about the same chunk count per ring, so cost grows with the area seen, not the distance.
- Hysteresis (`Hold`) cuts rebuild storms when the camera hovers near a boundary.
- Dive lead (`Motion::lead` in `worker.rs`, `TERRANE_RING_LEAD=off`): descending faster than 16 blocks/s, the rings
  centre 1 s of the descent below the camera (at most 48 blocks), so a dive wants the fine ground below before it
  arrives; `Hold::recenter` puts them back on the camera when it ends. Leading sideways or up was measured and dropped
  (turns faced the coarse side; a climb coarsened the ground early). Chunks under an empty coarser chunk build last (`TERRANE_BLANK_LAST=off`).
- Gliding the ring boxes in the shader (tried 13 Dec) did not lower the level switches: the coverage masks hand whole
  chunks over when a box moves, so a slide of the blend band alone changes nothing.
- Frustum culling: CPU planes test per chunk, or on the GPU with one compute pass per frame.
- `TERRANE_CULL=off|cpu|frustum` (default `frustum`). Use `cpu` or `off` to measure the cull's own cost.
- `TERRANE_SORT_OPAQUE=1|on`: nearest-first opaque draw order for early depth rejection. Off by default (#289). The
  reason is in the decision file; read it before you turn it on, and re-measure on the PC.
- `TERRANE_CROSSFADE=off`: a diagnostic that disables the fade.
- Measure with `cullcount` (faces drawn per view, and how many face away from the camera) and `lodsheet` (a picture of
  each level).

## How to test

- Streaming as the player sees it: `TERRANE_STREAM_CHECK=all` (see `crates/terrane_app/src/stream_check.rs`). Capture
  presets set `Pool::instant`, so they never show the reveal or the ring timing: do not judge streaming from captures.

- `cargo test --release -p terrane_core`: `tests/core.rs` and the `lod.rs` unit tests (`keep_draws_each_fragment_at_least_once_and_only_in_bands`,
  and the ring tests; find them with `grep -n "fn " crates/terrane_core/src/lod.rs` under `#[cfg(test)]`).
- `cargo test --release -p terrane_app`: `cull.rs` and `pool.rs` tests (inferred from their `#[cfg(test)]` blocks).
- `cargo run --release -p terrane_core --bin cullcount -- 7` and `--bin lodsheet -- 7 <out>`.
- Visual: capture presets `far_view`, `ring_band`, `ring_water`, `terraces`, and the `near_far_*` set (see
  `rendering/capture-and-profiling.md`). A crossfade change needs the PC GPU run after merge.

## Related decisions

- `memory/decisions/2026/2026-11-30-lod-transitions.md`: hysteresis now, dither crossfade next, no geomorphing.
- `memory/decisions/2026/2026-12-03-lod-crossfade.md`: each ring keeps its fragments across the band.
- `memory/decisions/2026/2026-12-04-crossfade-radius-and-leaves.md`: radius floor 6, no crossfade on leaves.
- `memory/decisions/2026/2026-11-30-frustum-not-cave-culling.md`, `2026-12-01-cull-default-frustum.md`
- `memory/decisions/2026/2026-11-30-gpu-driven-culling.md`, `2026-11-30-coarse-first-build-order.md`
- `memory/decisions/2026/2026-12-04-nearest-first-opaque.md`
- `docs/engine/RENDERING_ROADMAP.md` (the S and U items).
