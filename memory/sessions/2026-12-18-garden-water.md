# Garden water (18 Dec 2026)

## Made
- `garden_water.rs`: pure overlay on garden_layout (`overlay`, `cell`, `footprint`). 5 wobbly lakes, 2 spline rivers (smoothed, width wobble, U bed, never climbing, whole-block drops), spline aqueduct (constant slope, arches/piers, cutting where ground is high, 3-wide spill into the east lake), banks blended over 7 blocks, sand/gravel shores with reeds/ferns/flowers, gravel shore trails, plank footbridges with rails, docks with lanterns.
- `bin/gardenwater.rs`: hillshaded top-down render with crops. Pictures in /mnt/project-files/garden-water/.

## Verified
- 8 unit tests pass (determinism, rivers never climb, aqueduct slope and spill, water contained, spawn clear, registry blocks). Top-down pictures looked at.

## Not verified
- Not run in the game, no 3D or GPU look. Nothing calls `garden_water::cell` yet: the world build (thinway.rs `garden_layout::cell`) needs that one-line swap. Layout is being split by PR 1599; the grid avenues and plots overlap the lakes until the map thread re-lays them around `footprint`.

## Next
- Swap the call site; align the five rim falls with garden_underside FALL_DIRS; move to the 1599 folder layout (water.rs) once it merges; 3D capture.
