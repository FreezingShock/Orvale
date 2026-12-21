# 2026-12-21 portal crossing: after the PC run of #1875

## Found (PC, main 93d99bbc, two runs a side, 23 trips each)
- The swirl lifts 3 ms after the walk-in (old way 139 ms). Frames over 50 ms did not change: 77 to 98 a run, 80 to 84 the old way.
- Nearly all of them fall after the arrival, while the world streams in, and every span is stretched at once (chat 15 to
  47 ms, uniforms 10 to 38 ms, acquire and present 0). The main thread is starved or blocked, not one slow function.
  Which of the two (CPU time, or the shared heap lock with 12 mesh threads) is not known yet.
- The look film ran 55 frames in well under a second, so it walked in before the Garden had loaded and filmed the held
  swirl, which was a near still mosaic of 72-pixel squares.

## Made
- The swirl over the screen: cells about half the size, turning at 7 rad/s, pulling out to show its arms, gone in 0.22 s (was 0.3).
- A frame stops taking chunk messages at 15 ms (or a quarter of a slow frame's time), even below its 48.
- `dim: swap` names its steps (save, move, gpu, load), for the one 70 ms swap in 46.
- `portal_home.input` and `portal_stages.input` wait in real time as well as in frames.

## Verified (how)
- `terrane_app` lib tests. Both ways in and home on lavapipe, seed 7; crossing frames looked at.
- Loading on a 1 fps box with the cap: ground near in 1.8 s, 1.3 s before it (one run each, noisy). A flat 15 ms cap failed there.

## Not verified
- On the PC: whether the cap lowers the worst frames, or slows the arrival.

## Next
- PC: `dimension_stress.input` default, `TERRANE_MESH_THREADS=5`, `TERRANE_LOW_PRIORITY_WORKERS=1`: tells CPU time from heap lock.

## Lessons
- A film script that waits in frames beats the loading on a fast PC: `docs/pitfalls/input-scripts.md`.
