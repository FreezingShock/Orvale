# 2026-11-30: port the style lab's water glare and shoreline lines (thread `claude/project-thread-xh97us`)

## Made
- Glare, from `reference/style-lab/voxel-style-lab.html` `waterP`: each quarter-block cell tilts its normal by
  a hash that drifts over time, and a pow-160 sun lobe at 1.6 catches only the cells that reflect the sun
  into the eye. This replaces the wide wave-normal glitter, which streaked. It applies over all water.
- Shoreline foam: thin white lines along the sides of shore cells that touch land. `mesh.rs` now sets
  bits 48 to 51 for the four sides that touch land (at the water's level or the one below). `water.rs`
  puts those bits in the vertex green channel and the level of detail in blue. `water.wgsl` measures the
  distance to each marked side inside the cell, so the line is as thin as the cell allows.
- Caustics: kept near the coast (4 blocks of water), at `CAUSTIC` 0.3, down from the lab's 0.5 because
  the earlier PC pass called the waterline busy.
- The depth-1 foam band and the shimmer are removed.

## Verified
- `cargo test --release --workspace`: pass, including the naga validation of `water.wgsl`, and
  `only_water_beside_land_is_flagged_as_shore` on the four-bit mask.

## Not verified
- Nothing seen on screen. The coordinator's headless captures are the check: before and after.

## Not ported
- The lab's offshore secondary line at about 1 block of depth. Our depth is per column, so a line there
  needs neighbour depths across chunks, which the mesh does not have yet.
- The lab's wobble on the shore line is kept small.

## Next
1. Coordinator captures before and after on a lake and the sea.
2. If the offshore line matters, pass neighbour depths into the water mesh, then add it.
