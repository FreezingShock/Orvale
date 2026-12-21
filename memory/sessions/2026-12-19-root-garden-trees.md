# 2026-12-19 Root every Garden tree into the ground

## Made
- `tree_cell` (garden_layout/trees.rs): the lowest root/trunk layer now extends straight down to the terrain (up to 24 blocks), and wood beats leaves.
- `overlay` (garden_layout/mod.rs): a tree's wood is not cut by the water bank blend's Air/tall_grass.
- New test `tree_roots_reach_the_ground` (audit.rs); rule 31 in docs/world/PLACEMENT.md.

## Verified (and how)
- The new test found 430 hanging root cells on main, 84 after the fill, 0 after leaves and bank blend were handled. Full `cargo test -p orvale_core` passes (1410).

## Not verified
- Not seen in the game: no capture taken. Check the two oaks from Nate's screenshots with tools/snap.sh from below.
- No bench run (the fill only runs for cells under a tree's footprint).

## Next
- Look at a few slope oaks with snap.sh; roots on steep drops may now look like tall stilts, which would want shorter, tapered roots.
