# 2026-11-30: cull chunks outside the view (cave culling dropped)

## Made
- `terrane_app/src/cull.rs`: `Frustum` from the view-projection matrix (Gribb and Hartmann planes, depth 0 to 1).
  `contains_chunk` tests a chunk's box at its own level. Three unit tests: ahead, behind, far to the side, above,
  past the far plane, at the edge; and level-4 chunks use their own size.
- `main.rs` (small, outside the cull list): `mod cull`, `draw` takes `&cull::Frustum` and skips chunks outside it in
  the main pass (it iterates `chunks.iter()` now). `frame` builds the frustum from `view_proj`. Shadow pass and water
  pass are unchanged.
- Connectivity culling was built in `terrane_core` (flood-fill per chunk, walk from the camera), measured, and removed
  before the PR. See `memory/decisions/2026/2026-11-30-frustum-not-cave-culling.md`.

## Verified
- `cargo test --release -p terrane_app cull`: 3 pass. `cargo build --release -p terrane_app` builds on Linux (container, no GPU).
- Connectivity measurement (`terrane_core` example, scratch only): visible quads 100.0% at four cameras on seed 7,
  so the walk hides nothing. 0 caves are generated (`grep -i cave crates/terrane_core/src` is empty).
- Frustum estimate at the default 60 degree vertical fov, pitch -0.2, same view as `bench` (seed 7, scratch example,
  sphere test, so an upper bound on what the box test keeps): quads in view 33.1% at spawn, 31.6% at 150 blocks up,
  32.2% at (400, 64, -300). Non-empty chunks in view: 373 of 1,106 at spawn, 289 of 902, 322 of 1,048.
- Captures under Xvfb with software Vulkan (mesa), presets plaza, far_view, ring_water, underwater, shore_band,
  seed 7, from this branch and from origin/main. Result under Not verified.

## Not verified
- Frame time on the GPU: not measured. Needs the PC (capture presets or a timed run).
- Software Vulkan is not the PC's GPU, so the look is judged only roughly.
- Pixel comparison: the water glare reads a clock (`water.rs`, `start.elapsed()`), so runs of the same build differ.
  Two baseline runs differ from each other as much as the new build differs from the baseline: plaza 2,341 vs 3,065
  to 4,363 pixels, far_view 19,967 vs 18,924 to 20,015, ring_water 56,675 vs 55,232 to 55,921, shore_band 46,793 vs
  48,587 to 49,748, underwater 169,429 vs 59,535 to 151,451 (fuzz 2%, ImageMagick AE). No culling error shows, but
  this is not a pixel-exact proof.

## Next
- For an exact comparison, freeze the water clock in capture mode, then compare again.
- Back-face culling of the opaque list (needs a winding check in `expand`).
- Empty chunks are already not stored (`verts.is_empty()` removes them), so no change needed there.
