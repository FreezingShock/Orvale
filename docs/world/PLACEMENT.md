# Placement rulebook

Where things go. Read before you place a building, tree, path, crop field or prop. Rules from Nate; newest wins.

Check your work with `tools/snap.sh` (3D views of any spot, the Garden included, in seconds a view; see `docs/kb/PATTERNS.md`).
Status: **test** = enforced by a test (path in `crates/orvale_core/src/`), **manual** = check the capture yourself.

1. Nothing floats. Every block, tree and prop touches ground or a support. (test: `garden_layout` trees/buildings tests; floating-tree scan)
2. Buildings stand on level, dry ground with real registry blocks. (test: `buildings_stand_on_level_ground_with_real_blocks`)
3. No building on a water footprint, lake or river channel. (test: `garden_water::footprint`, `water_is_contained`)
4. Walkable ground steps by 2 blocks at most. (test: `walkable_ground_steps_by_two_at_most`)
5. A tree has no neighbour more than 1 block higher; no trunk in a wall. (test: `trees_grow_everywhere_they_should`; verify the exact check there)
6. Spawn and portal stay clear and the player faces the whole island. (test: `portal_and_spawn_stay_clear`, `arrival_is_on_the_south_edge_facing_the_island`)
7. Layouts are organic, never grid-aligned: terraces, gardens, paths curve and vary in size. (manual)
8. Paths follow contours and meet doors; no path ends in nothing. (manual)
9. Varied heights: fields at different levels, buildings on different terraces. (test: `terrain_has_varied_heights_and_rock`)
10. Water goes where it can go: rivers never climb, aqueducts keep a steady slope, every rim fall has a feeder. (test: `rivers_never_climb`, `aqueduct_has_a_steady_slope...`, `every_rim_fall_has_a_feeder_stream...`)
11. An aqueduct mouth is seamless with its source lake: no gap, no step. (manual)
12. Wild edges: the map rim is grass, vegetation and big old oaks, never farmland. (test: `the_coast_is_wild_and_has_old_oaks`)
13. Farmland varies in size and look; mix fields, barns, scarecrows, windmills. (manual)
14. Every placed id exists in the block registry or falls back. (test: `every_cell_it_places_is_a_registry_block`, `hooks_fall_back_to_blocks_that_exist`)
15. Generation is deterministic from the seed and independent of load order. (test: `deterministic`)
16. Structures fit the border and height range. (test: `everything_fits_inside_the_border_and_height_range`)
17. Hand-built beats generated: for hero pieces (barn, windmill, bridge) prefer a saved structure placed by code over code-drawn shapes. (manual)
18. One central island, not scattered ones. Spawn on one edge with the whole island ahead. (test: `the_island_is_one_piece`, `arrival_is_on_the_south_edge...`)
19. Lakes connect to paths (bridge, dock or shore walk). (test: `footbridges_and_docks_exist`)
20. A central area with a barn and bigger trees. (manual)
21. Nothing cuts into a mountainside: buildings and paths sit on ground, never half inside rock. (manual)
22. Irrigation channels sit level with the fields they feed. (test: `hearth_rows_are_ready_and_irrigated`; level check manual)
23. The island is raised for a deep, complete underside. (test: `inland_is_deeper_than_coast`)

## Ideas to try
- Max slope beside a trunk as a test; doors face the path; a bench or lantern every N path blocks; a "footprint overlap" scan across all structures.

## How to add a rule
Append new rules from Nate at the bottom of the list, with his date. Work that teaches a lesson adds a rule here (or in DETAIL / TERRAIN), marked test or manual, in the same PR. See also DETAIL.md and TERRAIN.md.
