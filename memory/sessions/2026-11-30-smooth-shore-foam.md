# 2026-11-30: smooth shoreline and offshore foam

## What changed
- The mesher now counts, for each grid corner of a water cell, how many of the four cells around that corner are land (solid at the water's own level) and how many are deeper water (water with water under it). Counts go in a parallel `Mesh::water_corners` vector, four 4-bit land counts and four 4-bit deeper counts per quad.
- The per-side block-edge masks (bits 48 to 55) are gone. Each water vertex carries the counts for its own corner in the colour: green is land times 63, blue is deeper times 63, and alpha is face plus 8 times the level of detail.
- `water.wgsl` interpolates the counts across the cell and draws foam where the land share is 0.44 (the shore line, about 0.12 of a cell into the water) and where the deeper-water share is 0.44 on depth-1 cells (the offshore line, at 0.7 strength). The line is an iso-line, so it follows diagonal shores and carries across cell boundaries.
- Tests: `a_seabed_step_under_open_water_is_not_shore`, `a_shallow_cell_sees_the_deeper_water_at_its_corners` and `only_water_beside_land_counts_land_at_its_corners` now check corner counts.

## Verified
- `cargo fmt --all`, then `cargo test --release --workspace`: all pass, including naga validation of `water.wgsl`.

## Not verified
- Not seen running. The PC capture is the check: diagonal shores should curve, and the offshore line should be visible from above.
- The dark line in the side view is not diagnosed. The likely cause is the seabed's step risers (solid faces) seen through the translucent water, or their shadow. This is a guess and needs a capture.
- The iso-line approach is linear interpolation over each quad's two triangles, not a true distance field. It may still show small kinks where the counts change fastest.
