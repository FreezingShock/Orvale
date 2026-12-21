# 2026-12-19 Title stage clears canopies

## Made
- `garden_layout::canopy_top(x, z)` (estimated leaf top of trees near a spot) and a height table in `title_stage`: the eye clears leaves by 3 blocks, the need is widened 10 s and averaged 12 s so it glides over a crown without a pop.
## Verified (how)
- `cargo test -p orvale_core --lib title_stage` (adds: no canopy at the eye, height change under 4 blocks per 0.5 s). `cargo check -p terrane_app` builds.
## Not verified
- Not seen on the GPU: needs the PC lap capture again (about 70 s in, behind Play).
## Next
- If the canopy estimate (y0 + 2h + 6, reach h/2 + 8) is too high or low, tune it from the capture.
