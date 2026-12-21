# 2026-12-21 Lodge on the upper terrace, ridge pool on a ledge
## Made
- Fletcher's Lodge moved from (-44, 113) to (-45, 115): its floor is now the upper terrace, so nothing rises over the yard.
- Plunge pool rebuilt in `garden_water.rs` `window_fall`: radius 6.8, shallow edge, centre three deep, five clumps of boulders
  2 to 4 blocks over the water, back wall open to the sky, and a rock slope down the gully under it instead of a pillar.
- Yard wall lanterns: one every fifth cell on every side (the old pattern put one on each block of east and west walls).
- Removed a leftover debug print from `window_fall`.
## Verified
- `cargo test --release -p orvale_core`; headless captures of the pool (front, both sides, far) and the lodge (top, front, south-east).
## Not verified
- PC/GPU. From the valley floor the rim hides the water; only the fall and ledge show.
## Next
- PC poses (DIM=garden): in 4 166 -102, in 12 168 -100, in -10 170 -98 and in -14 176 -88, all at 0 160 -114; lodge in -45 168 116 at
  -45 134 115 and in -26 146 134 at -45 134 115.
- After PR 1783 merges, check that paths and trees meet the greenhouse and orchard sites.
