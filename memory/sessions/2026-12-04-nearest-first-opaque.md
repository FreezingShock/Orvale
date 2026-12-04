# Session 4 Dec 2026: opaque chunks drawn nearest first

## Made

- Pool: `write_order` sets per-page draw ranks for the culler and the page order for opaque draws. `draw_rank` is a
  pure function with a unit test (permutation, nearest first). `draw_visible` sorts opaque chunks by distance on the
  CPU path.
- Culler: `gpu_cull.wgsl` writes each slot's draw to its rank (binding 3, `Page::order`).
- Toggle `TERRANE_SORT_OPAQUE` (default on; `0` or `off` restores slot order). Leaves keep page order.

## Verified

- `cargo test --release -p terrane_app --no-default-features pool`: 5 pass. Boundary guard: pass.
- Game builds on Linux with the change.
- Lavapipe captures, seed 7, sort off vs on (presets spawn, far_view, sea_high, shadow_close, village_windows,
  ring_water). Same-mode reruns were identical, so the differences are from the sort.
  Differing pixels (of 921,600): spawn 0, sea_high 0, far_view 2, village_windows 4, shadow_close 28, ring_water 20.
  Largest per-channel change 125 of 255, at a few pixels on coplanar faces.

## Not verified

- Not pixel-identical. Opaque faces at equal depth resolve by draw order, so a few pixels change.
- No GPU frame times. The Mac run (TERRANE_GPU_TIME, settled spawn, far_view, sea_high, toggle on and off) is the check.
- The GPU path orders chunks within a page and orders pages by their nearest chunk. Pages are large, so the order
  is partial there.

## Next

- Mac and PC A/B with the toggle. If the gain is small, the decision is whether to keep the default on.
- If exact pixels matter, the tie pixels need a deterministic rule, which the depth test does not give.
