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
24. Buildings: the lowest wall block touches its own column's ground, the ground is not above the floor, and no rock lies under the site. (test: `garden_layout::audit::buildings_touch_the_ground_and_do_not_cut_slopes`)
25. No building site (radius plus 1) and no tree trunk lies on the water footprint (lake, river, bank, trail, bridge); the bank blend reshapes the ground there. (test: `nothing_stands_in_the_water`)
26. Lamp posts and props stand on their own column's ground. (test: `props_stand_on_the_ground`)
27. Trees on mountain rock only on gentle ground (nothing within 2 blocks more than 1 off); trunks never beside terrain more than 1 block higher. A tree on a slope looks like it floats. (test: `trees_stand_free_of_the_terrain`)
28. Great oaks and big crowns stand well clear of hero buildings so the barn reads from the ground (about 40 blocks from the great barn). (manual: snap.sh from the south-east)
29. Field irrigation rows that end near water get a feeder ditch to it, so channels start wet; rows that end at a terrace step line up with a lower run for a channel fall. (test: `feeder_ditches_bring_water_to_field_channels`, `channels_fall_between_terraces`)

30. Generated water is settled: run the fluid rules over it and nothing moves. No cube hangs over air, no source opens onto air, every fall is 7 on top and 8 below and lands in water, and water that reaches the island edge falls off as a column to the world floor (y 0) with a small pad. (test: `garden_water::generated_water_is_settled`, `no_water_floats`, `falls_off_the_edge_reach_the_floor`, `steps_in_a_river_are_falls`; `all_garden_water_is_settled` is the slow whole-island version; Nate, 18 Dec.) Steps in a river are at least 2 blocks: a 1-block step cannot settle. Check by hand with `cargo run --release -p orvale_core --bin gardenwaterscan` and `gardenslice x z y0 y1`.

31. Every tree's roots and trunk touch the ground: where the ground falls away from a tree's foot, the root footprint runs straight down to the terrain, and wood beats the water bank blend and leaves. (test: `tree_roots_reach_the_ground`; Nate, 19 Dec; a slope-side Garden oak had floating roots.)

32. Directional and blockstate blocks name their facing on purpose and are audited: roof stairs face their low edge away from the ridge, each with an inverted `_top` stair under it so the roof reads full from inside; stations (`loom` is the south-facing item, `_w/_n/_e` the rest) face into the room; a bed's head half lies the way the foot points. (test: `garden_layout::weaver::directional_blocks_face_the_right_way`; Nate, 20 Dec.)
33. A Garden villager's own job block and bed are listed in `villagers::garden::HOMES` and the test `homes_match_the_building` reads them back from the layout; every directional block (stair, chest, furnace, lectern, bed) is named for the way it faces and a test reads the names back. Sites keep clear of each other: r1 + r2 + the 5-block blend. (test: `garden_layout::study::tests`; Nate, 20 Dec.)
34. A building site's box can overlap a neighbour's (`building_cell` keeps looking when one returns nothing), and hero buildings keep trees clear for a yard (Fletcher's Lodge: radius plus 9). (test: `buildings_touch_the_ground_and_do_not_cut_slopes`; manual: `tools/snap.sh` from the lane; 20 Dec.)

## Lessons (Garden, 18 Dec)
- A new overlay (water, mountains) changes the ground other generators were tuned to: re-run the audit tests after merging, and move sites rather than loosening a test.
- Water the fluid sim has not seen is only safe if it already is what the sim would make: generate flow cells (7 and 8) for falls, never a source block hanging in air. The world builder (`thinway::dimension_blocks`) must ask the overlay for void columns and for cells under `bottom`, or falls off the edge and fill under dug ground silently vanish.
- Keep one overlay owner per cell: an overlay that calls `column()` is safe, a `column()` that calls the overlay deadlocks the `OnceLock`.
- A hard cutoff in a height function (a radius test that clips where the bump is not zero) makes a cliff; test with the neighbour-step scan.
- Windmill sails and eaves may overhang a slope; audit the base block, not every block.

- A levelled site whose centre sits on the lower of two terraces carves a bowl with a curved riser round it. Move the centre a few blocks up the step instead of adding terraces (Fletcher's Lodge, 21 Dec).
- Water on a cliff needs a ledge the mountain could carry: fill the gully between two ribs with a rock slope, then cut a pool at least 13 blocks across. Patching the rim of a 4-block pool on a pillar failed three times (plunge pool, 21 Dec).
- A repeat such as `(a * x + b * z) % n` must step along x, z and both diagonals: with `b` a multiple of `n`, one wall got a lantern on every block (21 Dec).

- A cliff fall needs a source you can see and something to break it: cut a cleft with a stream on its floor, step it over ledges at least 2 down each. A bare column from a hole reads as a pillar. Boulders on the lips read as dark holes in the water; vary the height and reach of each ledge instead, and make the fall a good part of the cliff's height or it vanishes from the paths (ridge waterfall, 21 Dec).
- A water column in `garden_water` clears everything above it to the sky unless `roof` is set, so a channel under a mountain slices it open even when the walkway beside it has a ceiling. Check a tunnel from the air, not only from inside (test: `the_ridge_river_never_sees_the_sky_inside_the_mountain`, 21 Dec).
- A river tunnel reads as a culvert when its width, roof and floor are constant. Vary the water's width along the way, let the walls stand back unevenly, vault the roof, and floor it in the mountain's stone; keep paving for bridges (21 Dec).
- Water steps are two blocks or more: a one-block step is not settled, its water creeps over the pool below. Rocks standing in a fall break it the same way, so put them beside the water (21 Dec).
- Where a tunnel or bridge meets a lake, start from the lake's graded bank (`Col::land`), not from the mountain that stood there. Clearing the bank and going back to the old height left a pillar on each side of the mouth and a knob on the hill, through two passes of dressing them up (22 Dec).
- A small hump reads as a separate knob while it falls away on every side and wears a white cap. Run one side nearly level into the higher ground behind it, and keep its surface like its neighbors' (22 Dec).
- Build a tall fall as one joined sheet that widens at each ledge, with gently bowed lips. Lanes that jut out one by one, or strands round a rib of rock, read as pillars on the PC (22 Dec).

## Ideas to try
- Max slope beside a trunk as a test; doors face the path; a bench or lantern every N path blocks; a "footprint overlap" scan across all structures.

## How to add a rule
Append new rules from Nate at the bottom of the list, with his date. Work that teaches a lesson adds a rule here (or in DETAIL / TERRAIN), marked test or manual, in the same PR. See also DETAIL.md and TERRAIN.md.

32. Garden villagers each have their own house or area with their own job block and bed, named in `villagers::garden::HOMES` (one line per villager). A home's block and bed are real registry blocks facing the way the layout says; the Growers' compost bins face east (`compost_bin_e`) under a lean-to, beds run foot to head toward the back wall. (test: `garden::homes_match_the_building`; Nate, 20 Dec.) Roof stairs get an upside-down stair under them so the roof reads full from inside.
