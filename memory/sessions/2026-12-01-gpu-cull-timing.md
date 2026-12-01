# GPU culling: cut the CPU overhead and add GPU timing

## Made
- Cull bind groups are cached per page (made on first use, dropped on resize). Before, two were created per frame per page.
- Hi-Z is built once per frame, after the first draws, and the pyramid serves next frame's pass A. Before, it was built
  twice (mid-frame and end of frame), each as 12 compute passes plus a bind group.
- Hi-Z copy and reduce are one compute pass.
- `TERRANE_GPU_TIME=1` turns on GPU pass timing (`gpu_time.rs`). It needs TIMESTAMP_QUERY, so it does nothing on an
  adapter without it, and prints a note saying so. Timestamps are read back a few frames late from a ring of three
  staging buffers, so nothing waits for the GPU. Every 60 frames it prints medians for cull A, main, hi-z + cull B,
  pass 2 and the total, in ms. The hi-z value says n/a when occlusion is off.
- Default `TERRANE_CULL` is `frustum`. `full` enables Hi-Z. See `decisions/2026-12-01-cull-default-frustum.md`.
- Removed a duplicated comment line left by a merge in `main.rs`.

## Verified
- `cargo test --release -p terrane_app --locked`: 28 passed. `cargo test --release -p terrane_core --locked`: 26 passed.
- `cargo build --release -p terrane_app --locked`: builds. Only warning is in `crates/orvale/src/sprites.rs` (not this change).
- Captures under lavapipe (xvfb, seed 7, presets spawn, far_view, ring_water, shadow_close, underwater), same binary:
  `TERRANE_CULL=full` against `TERRANE_CULL=off`: spawn 162 px differ, shadow_close 7 px, far_view 9,736 px
  (noise floor 12,568 from base vs base2), ring_water 38,875 px (floor 35,843), underwater 127,579 px (floor 50,278).
  The underwater pair looks the same, with the near kelp a few pixels offset, which fits time-based sway. Not proven.
- Live stats at spawn: full held back 5 of 386 kept chunks; pass B drew 0; draw calls 16 (full) against 8 (frustum).
- Lavapipe GPU timings (software Vulkan, so not meaningful for absolute cost): cull A about 0.8 to 1.1 ms,
  hi-z + cull B about 15 ms, pass 2 about 32 to 39 ms. The software rasteriser dominates; use these only for the
  shape of the breakdown.

## Not verified
- Anything on the RTX 3060 Ti (GPU timings, CPU frame times with each mode).
- Any Mac (Metal takes the CPU path, unchanged here).
- Far views with occlusion (held-back counts there are unknown).
- Pass B reveal path: still no run where it draws a chunk.

## Next
- PC thread: `set TERRANE_GPU_TIME=1` and `set TERRANE_CULL=off`, then default, then `full`, with TERRANE_FRAME_LOG,
  and send the medians plus the held-back count from TERRANE_CULL_STATS at a far view.
- If occlusion still costs more than it saves on the PC, delete it or keep it opt-in. If it saves more GPU time than it
  costs CPU time, change the default back in `gpu_cull.rs` (`Mode::from_env`).
