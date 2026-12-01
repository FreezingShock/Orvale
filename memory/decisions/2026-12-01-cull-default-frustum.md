# Default chunk culling is frustum only; Hi-Z occlusion is opt-in

Status: Decided (CPU-side timing from the PC on main 99842ee; GPU timing on the PC still to be run with TERRANE_GPU_TIME=1)

## Decisions
- `TERRANE_CULL` default is now `frustum`: GPU frustum culling, one multi-draw per page, no depth pyramid.
  `TERRANE_CULL=full` turns Hi-Z occlusion back on. This supersedes the default part of
  `2026-11-30-gpu-driven-culling.md`; the rest of that decision stands.
- Hi-Z is built once per frame (after the first draws), not twice. Its pyramid is what next frame's pass A tests
  against. It is missing the chunks pass B revealed, which only means less culling, never a wrong hide.
- Cull bind groups are made once per page and kept until a resize, instead of every frame.
- Hi-Z copy and reduce run as one compute pass instead of 12.

## Why
- PC CPU frame times on main 99842ee (coordinator's numbers, median): off 1.35 to 1.38 ms, full 1.50 to 1.57 ms,
  CPU path 1.10 to 1.19 ms. Full costs about 0.15 ms over off.
- Occlusion earns little here. One live run at the spawn view (seed 7, lavapipe) with `TERRANE_CULL=full` held
  back 5 of the 386 chunks that frustum culling kept. Pass B revealed none. Frustum mode drew 8 calls; full drew 16.
- So occlusion pays a pyramid build, a second cull pass and extra draw calls every frame for about 1% fewer chunks
  at that view. Far views may hide more; that is unmeasured.

## Revisit when
- The PC GPU timings (`TERRANE_GPU_TIME=1`, run with each of `off`, `frustum`, `full`) show occlusion cutting
  GPU time by more than its CPU cost, or the held-back counts at far views are large (use TERRANE_CULL_STATS=1).
