# 2026-11-30: cull chunks outside the view (cave culling dropped)

## Made
- `terrane_app/src/cull.rs`: `Frustum` from the view-projection matrix (Gribb and Hartmann planes, depth 0 to 1).
  `contains_chunk` tests a chunk's box at its own level. Three unit tests: ahead, behind, far to the side, above,
  past the far plane, at the edge; and level-4 chunks use their own size.
- `main.rs` (small, outside the cull list): `mod cull`, `draw` takes `&cull::Frustum` and skips chunks outside it in
  the main pass (it iterates `chunks.iter()` now). `frame` builds the frustum from `view_proj`. Shadow pass and water
  pass are unchanged.
- Connectivity culling was built in `terrane_core` (flood-fill per chunk, walk from the camera), measured, and removed
  before the PR. See `memory/decisions/2026-11-30-frustum-not-cave-culling.md`.

## Verified
- `cargo test --release -p terrane_app cull`: 3 pass. `cargo build --release -p terrane_app` builds on Linux (container, no GPU).
- Connectivity measurement (`terrane_core` example, scratch only): visible quads 100.0% at four cameras on seed 7,
  so the walk hides nothing. 0 caves are generated (`grep -i cave crates/terrane_core/src` is empty).
- Frustum estimate at the default 60 degree vertical fov, pitch -0.2, same view as `bench` (seed 7, scratch example,
  sphere test, so an upper bound on what the box test keeps): quads in view 33.1% at spawn, 31.6% at 150 blocks up,
  32.2% at (400, 64, -300). Non-empty chunks in view: 373 of 1,106 at spawn, 289 of 902, 322 of 1,048.
- Captures under Xvfb with software Vulkan (mesa), preset list plaza, far_view, ring_water, underwater, shore_band,
  desert_far, seed 7, built from this branch and from origin/main. See the note under Not verified for the pixel
  comparison result.

## Not verified
- Frame time on the GPU: not measured. Needs the PC (capture presets or a timed run).
- Software Vulkan is not the PC's GPU, so the look is judged only roughly.
- Pixel comparison: the water glare uses a clock (`water.rs` `start.elapsed()`), so two runs of the same build are not
  expected to match exactly. A second baseline run was started to measure that noise floor.

## Next
- If the noise floor is at the level of the diffs, compare with the water pass off or with a fixed clock.
- Back-face culling of the opaque list (needs a winding check in `expand`).
- Empty chunks are already not stored (`verts.is_empty()` removes them), so no change needed there.
