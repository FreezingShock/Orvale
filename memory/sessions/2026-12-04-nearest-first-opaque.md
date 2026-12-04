# Session 4 Dec 2026: opaque chunks drawn nearest first

## Made

- Pool: `write_order` sets per-page draw ranks for the culler and the page order for opaque draws. `draw_rank` is a
  pure function with a unit test (permutation, nearest first). `draw_visible` sorts opaque chunks by distance on the
  CPU path.
- Culler: `gpu_cull.wgsl` writes each slot's draw to its rank (binding 3, `Page::order`).
- Toggle `TERRANE_SORT_OPAQUE` (default off after review; `1` or `on` turns sorting on). Leaves keep page order.

## Verified

- `cargo test --release -p terrane_app --no-default-features pool`: 5 pass. Boundary guard: pass.
- Game builds on Linux with the change.
- Lavapipe captures, seed 7, sort off vs on (presets spawn, far_view, sea_high, shadow_close, village_windows,
  ring_water). Same-mode reruns were identical, so the differences are from the sort.
  Differing pixels (of 921,600): spawn 0, sea_high 0, far_view 2, village_windows 4, shadow_close 28, ring_water 20.
  Largest per-channel change 125 of 255, at a few pixels on coplanar faces.

## Correction

The lavapipe A/B is noise-limited. Two sort-off runs of the same binary differed by 870 px (far_view) and 32 px
(sea_high), even with TERRANE_CAPTURE_HOLD=5. Read the 0 to 28 px sort figures as unproven, not as a small real
difference. Repeatable captures need a settled frame check first (TERRANE_FRAME_LOG_SETTLED).

## Not verified

- Not pixel-identical. Opaque faces at equal depth resolve by draw order, so a few pixels change.
- No GPU frame times. The Mac run (TERRANE_GPU_TIME, settled spawn, far_view, sea_high, toggle on and off) is the check.
- The GPU path orders chunks within a page and orders pages by their nearest chunk. Pages are large, so the order
  is partial there.

## Decision after review

The coordinator flagged flicker on coplanar faces, where order changes with distance. Sorting is off by default
until the Mac and PC timings show a gain, or the coplanar faces are fixed at their source.

## Next

- Mac and PC A/B with the toggle. If the gain is small, the decision is whether to keep the default on.
- If exact pixels matter, the tie pixels need a deterministic rule, which the depth test does not give.
