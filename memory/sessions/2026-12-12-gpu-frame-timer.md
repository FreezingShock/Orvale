# 2026-12-12 Fix the GPU frame timer

## Made
- Root cause of "TERRANE_GPU_TIME=1 prints nothing" and likely the p99 spikes: the `log_line` thread called `log_line` on
  every line it received, so lines looped back into its own channel, never reached stderr, and the thread spun a core.
  Now `eprintln!`.
- Timer now reports shadow, cull, terrain, leaves, props, sky, main, water, particles, hand, screen and a total span.
  In-pass stamps (TIMESTAMP_QUERY_INSIDE_PASSES, requested only when the adapter has it) split the main pass.
- Frame log (`TERRANE_FRAME_LOG`) lines get `gpu_<pass>=..ms` from the latest 60-frame medians.
- Still off by default; readback unchanged (ring of 8 slots, never waits).

## Verified (and how)
- `cargo test -p terrane_app gpu_time`: 6 pass. `cargo check` clean on Linux.

## Not verified
- Nothing run on a GPU. Needs a PC run with `TERRANE_GPU_TIME=1`: lines print, p99 equals timer-off p99.
- If spikes remain after the log fix, suspect `device.poll` each frame or in-pass stamps; test `f3` mode and compare.
- Egui HUD (own encoders) is not timed. With TERRANE_SKY_HALF the sky is outside `main`, so `sky` reads about 0.

## Next
- PC run via the GPU-check thread, then decide whether the timer can default on for F3.
