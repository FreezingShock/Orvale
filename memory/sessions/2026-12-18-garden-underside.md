# Garden island underside (18 Dec 2026)
## Made
- `garden_underside.rs`: pure generator for the belly: cone taper, noise lumps, stalactite spires, warped strata, clay/gravel, ore veins, dirt skin with mossy cobble, hanging willow-log roots, static water channels at 5 rim "fall" rays (`FALL_DIRS`).
- `garden_layout.rs`: two small hooks (`bottom_for`, the below-soil branch of `cell`). `bin/gardenside.rs`: slices and depth map.
## Verified
- cargo test -p orvale_core garden (29 pass). Slice and below-depth images in /mnt/project-files/garden-underside/.
## Not verified
- Not seen in the running game; the water columns are static blocks, the water thread must decide flow. Depth is capped by FLOOR_Y 26 (void rescue is 24).
## Next
- Moss/vines on rim faces, glow crystals, match the water thread's fall positions to `FALL_DIRS`.
