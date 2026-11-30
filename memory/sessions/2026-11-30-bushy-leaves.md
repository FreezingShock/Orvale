# 2026-11-30: S4 see-through bushy leaves

## Made
- `mesh.rs`: `Mesh::inner` plus `mesh_padded_opts(p, depth, inner_leaves)`. With the option on, faces between
  neighbouring leaf blocks are kept (greedy-merged on their own mask). `mesh_padded` and `mesh_padded_depth`
  behave as before. `world.rs`: `mesh_seams` turns it on for lod 0 only.
- `main.rs`: `expand` returns the vertices and `Ranges` (opaque / shadow / total). Buffer order: opaque, outer
  leaves, inner leaves, bushy shells. Vertex alpha carries face (bits 0-2) and a leaf kind (bits 3-4).
  New `leaf_pipeline` (`fs_leaf`) draws after the opaque world. The shadow pass draws opaque + outer leaves only.
- Bushy shells (lod 0): one extra quad per outer leaf face, pushed 0.25 out and widened 0.25 each side, so the
  silhouette sticks out past the block edge. Same vertex colour as the leaf face, so grass/biome blend matches.
- `shader.wgsl`: `fs_main` became `shade()`; `fs_leaf` cuts a procedural mask (4x4 texels per block face, hash per
  texel, world-fixed): 30% holes on outer faces, 35% inner, 58% shells; inner faces 18% darker, shells 7% lighter.
  Holes fade out between 40 and 90 blocks so far canopies read as solid masses and nothing flickers.
- Far fallback: lod 1+ leaves are plain solid faces in the leaf pass, no inner faces, no shells.
- `bench` prints `inner` and `shell` counts. Presets `leaves`, `leaves_close`. Mesher test for `inner`.

## Verified
- `cargo test --release -p terrane_core` passes; `cargo build --release -p terrane_app` builds; `cargo fmt` clean.
- Bench seed 7 (Linux container), two runs each: mesh_seams 693/668 chunks/s after vs 707/709 before (within
  noise); generation unchanged. View totals: cutout 69,802, inner 4,340, shell 13,392 quads (about +2% of 995k).
- Captures with software Vulkan (lavapipe) under xvfb, before and after, `leaves` and `leaves_close`: holes,
  inner leaves visible through them, and fringe tufts past the block edges. Colours match the old leaves.

## Not verified
- Not seen on the PC GPU. Fragment `discard` on the leaf pass: the PC bench should check frame time in a dense forest.
- Shadows from leaves are still solid (cutout shadows are a follow-up). Autumn/gold/pine leaves share the code
  but only broadleaf green was looked at closely.
- Hole texel size and shares are first guesses; tune `HOLES_*` and `LEAF_TEXELS` in `shader.wgsl`.

## Round 2 (Nathan: smaller, multicoloured, every leaf, every distance, performant)
- Cause of "most trees not see-through": tree foliage was made of the ground blocks (ForestGrass, OliveGrass,
  PineGrass, Grass, and the Light shades), which are not leaves for the mesher. New blocks appended after Palm:
  `LeafMeadow`, `LeafForest(Light)`, `LeafOlive(Light)`, `LeafPine(Light)`, same colours as those ground blocks, and
  `ground_color::is_blended` blends them like the ground, so leaf and grass colour stay one per biome.
  `tree.rs` `Species::leaves` now returns them (one small edit; far LOD leaf carpet follows via `far_leaf`).
  Existing saves keep the old ids in already-generated trees; those trees stay solid until the chunk is regenerated.
- Shader: texels 1/16 block near, doubling at 36/80/180/400 blocks so a texel stays about a pixel and nothing
  shimmers. Holes ~47% (fine hash mixed with a coarse one so they cluster), fewer far away. Four shades per leaf,
  light ones warm, dark cool, rare 0.58 and 1.30 speckles. Every leaf at every LOD gets holes.
- Cost control: inner faces only the first two layers of a canopy; shells (0.3 out, 0.3 wider) and a second sparse
  shell (0.6 out, about every other sun/side face) in the finest ring only.

## Round 2 measured
- Bench seed 7, same container: main 1,049,671 quads (solid 837k, cutout 70k); this branch 1,684,518 (solid 315k,
  cutout 746k, inner 174k, shell 308k), so +60% quads, +~58 MiB vertices. mesh_seams 265-269 chunks/s vs main
  256-271: meshing speed unchanged. (Generation here reads 7.4 s on both; slower than the round-1 numbers because
  of other merged work, not this change.)
- Not measured: GPU frame time. No GPU here (software Vulkan only), so a dense-forest frame time on the PC is still
  needed; the likely cost is overdraw of the stacked leaf layers, not triangle count. First dials if it is too
  slow: drop `LEAF_SHELL2` in `expand`, then the inner faces (`inner_leaves` in `world.rs`).
