# 2026-11-30: GPU-driven drawing and occlusion culling (thread `claude/project-thread-svpkht`)

## Made
- `crates/terrane_app/src/pool.rs`: pooled chunk pages (range and slot allocators, first fit, joins on free), with
  the Record layout the GPU reads. Unit tests for allocators and the record size.
- `crates/terrane_app/src/gpu_cull.rs` + `gpu_cull.wgsl`: GPU frustum culling and the two-pass occlusion driver. Uses
  PR 73's `cull::Frustum` for its planes. Unit test for the GPU-path gate.
- `crates/terrane_app/src/hiz.wgsl`: depth pyramid build (copy and max-reduce).
- `crates/terrane_app/src/main.rs`: `Gpu` holds `pool` and `culler` instead of the per-chunk HashMap. Edits limited to
  the struct, `new` (feature request, culler), `resize`, `reset_world`, the shadow loop, `draw()` (passes A and B,
  water moved to the end), the mesh and drop messages, and the title (draw count).
- Depth buffer gains TEXTURE_BINDING for the pyramid.

## Verified
- `cargo test --release -p terrane_app`: 23 pass (includes the new allocator and frustum tests).
- `cargo build --release -p terrane_app`: builds on Linux. Warnings from `orvale` only (pre-existing).
- Headless captures (lavapipe, xvfb, seed 7, presets spawn, far_view, ring_water, shadow_close, underwater), comparing
  against the unmodified build. Two runs of the unmodified build differ from each other by about as much as the GPU
  path differs from it (far_view fuzzy 5%: base vs base2 12,568 px, base vs GPU 1,196 px; ring_water is the same
  order either way). The water clock and chunk timing make captures non-identical run to run. No sign of missing
  geometry in any preset.
- Debug stats (TERRANE_CULL_STATS): e.g. spawn view 707 chunks, pass A drew 139 to 408 of 700 to 1,000, Hi-Z held back 0 to 28,
  pass B drew 0, 4 to 6 draw calls per frame.

## Not verified
- Not run on the RTX or on a Mac. Lavapipe is software Vulkan: no GPU time, no timings that mean anything for the PC.
- The Hi-Z path with pass B drawing anything: pass B drew 0 in every preset here, so the revealed-chunk path is
  exercised only by the test in code review, not by an image.
- Windows and macOS builds are checked by CI only.

## Rebase note
Rebased onto main after PR 73 (c353252) and #75. Leaves are now their own record kind (opaque and leaves drawn
with their own pipelines). The CPU path reuses PR 73's frustum. Metal gets frustum culling and pooled buffers, no Hi-Z.

## Next
1. Open a draft PR, mark ready and enable auto-merge once CI is green.
3. PC: run the presets with `TERRANE_CULL=off` and default, time both, and check the screenshots.
