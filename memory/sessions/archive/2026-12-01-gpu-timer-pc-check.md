# GPU timer on the PC: the stall did not come back

## Made
- Nothing in the app. This log records the PC check that followed PR #92.

## Verified (PC, main abfe3f7, `TERRANE_GPU_TIME=1`, reported by the coordinator)
- The ~1 s per-frame stall from the earlier run is gone. No `frame phase ... took N ms` lines appeared, so no
  surface acquire, submit, timer or present call took over 50 ms.
- GPU medians (ms): cull 0.003, main 0.110, water 0.012, total 0.139.
- CPU frames: 0.5 to 1.1 ms median (570 to 630 fps). p99 5.6 to 8.5 ms, max 14.5 ms.
- The timer skipped about 40 frames per 60-frame window because all three staging slots were still in flight.

## Not verified
- What caused the stall. It stopped after Hi-Z was removed (PR #92), but the timer was not changed in a way that
  explains it, and no run isolated the cause. Treat the link to Hi-Z as unproven.
- Whether the 14.5 ms max and the p99 spikes come from the timer, the frame pacing or the scene.

## Next
- Ring size: with the timer on, about two thirds of frames go untimed at this frame rate. Raise `RING` in
  `gpu_time.rs` (say to 8) if the timings need to cover more frames. Not done here.
- If the stall returns, the `frame phase` lines name the phase. Keep the check in.
