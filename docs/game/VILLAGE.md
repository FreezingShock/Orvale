# The spawn village

The plaza at the origin is where the game starts. It is the one landmark you can walk into from
the first frame, so it has to look like somewhere people live.

Code: `crates/orvale_core/src/village.rs` (the content; it moved out of `terrane_core` in S1), `plan.rs` (`Kind::blend_outer`,
`Kind::clear_radius`, `Landmark::tree_allowed`), `terrain.rs` (the ground blend, one loop), `gen.rs`
(`landmark_block` hands `SpawnPlaza` to the village; tree candidates ask `tree_allowed`).
Offline pictures: `cargo run --release -p terrane_core --bin villagesheet -- <seed> <folder> [half-width]`
writes an oblique view and a top-down map from the generator's own blocks.

## Layout (blocks from spawn, x east, z south)

| Piece | Where | Notes |
| --- | --- | --- |
| Stone disc | radius 13 | Marble ring at 11.6 to 13 |
| Cairn | centre | Marble plinth, stacked stone, lantern at dy 10 (the landmark marker) |
| Well | (-7, 6) | Water pool, stone ring, posts and a plank roof |
| Tavern | (-22, -8), two storeys | Plank walls, tile gable, lit windows, stone path |
| Smithy | (8, -24) | Stone walls, open front, hearth and chimney, dark slate gable, stone path |
| Chapel | (24, -14) | Marble walls, dark hip roof, bell tower outside the back corner, stone path |
| Plaster cottage | (16, 16) | Birch walls, thatch gable, lit windows, dirt path |
| Timber cottage | (-14, 20) | Plank walls, tile hip, lit windows, dirt path |
| Small cottage | (-30, 12) | Birch walls, tile gable, dark windows (glass, #149), dirt path |
| Barn | (27, 14) | Tall plank walls, thatch gable, dark windows (glass, #149), dirt path |

Every door faces the plaza. Each house has a dirt or stone path from the disc's edge to its door.
Dirt paths have a band of trodden grass beside them (`WornGrass`).

The disc's outer 1.4 blocks are marble on purpose (`crates/orvale_core/src/village.rs`, `DISC - 1.4`). Unlit houses have glass in their window
spots; lit houses keep a lantern there.

Props: lantern posts (8, a trunk of three with a lantern on top), barrels, a bench, a cart,
a hay stack, two flower beds (roses and wheat), and low fences (birch posts, plank rails).

## Ground

- Inside radius 40 the ground is flat at the spawn height.
- The ground eases back to the land over a ramp that ends at 3.5 times the radius (140 blocks), so
  there is no cliff at the plaza's edge. The steepest step at 55 blocks out is now 0.3 blocks per block
  on the seeds scanned (1 to 40), down from 0.9 before.
- Trees are cleared to 56 blocks from spawn. Between 56 and 86 blocks the tree chance rises
  smoothly, so the forest edge is soft.

## Spawn view

The player starts at `village::spawn_view` (V6, 8 Dec 2026): standing on the plaza's west spoke at (-19, 4), eye height (feet on the paving, eye 1.62 above),
looking at the cairn. It is a walk-in view: lampposts, the well's roof, a cottage and the cairn with its lantern fan out in front of you, and there is no
drop from the sky. (Before, the eye was 14 blocks up at (-4, -4) and the body fell to the ground.) The sight line is clear of blocks, and a test walks it
(`spawn_view_is_clear_and_the_paving_shows_at_every_level`); another stands the body there and checks it stays on the ground
(`the_body_falls_onto_the_real_ground_at_spawn`, name kept). The south road is the market's awning, the north has the pad's lantern row and the east the button avenue, so the west
spoke is the one with a clear view. The title screen uses a different camera (`GAME.md`).

## Paving at every level

The plaza's paving is set on the column top (`terrain::column_with` calls `village::surface`), not only in the
landmark pass. The landmark pass samples at each level's cell centres and never reaches the ground layer on some
levels, which showed sand or dirt from far away.

The coarse levels also cannot sample one point per cell and keep the village. A one-block wall or roof sits between
the sample points, so it vanished at levels 1 to 3 and left floating roof fragments and dark blobs. The spawn plaza
therefore takes, for each cell, the topmost village block found anywhere in the cell's cube (`gen::landmark_cell`).
Level 0 is one block per cell, as before. Other landmarks still sample the cell centre.

The flat ground is a circle, not a square. `Kind::blend_flat` makes the spawn plaza exactly its own height out to
1.4 radii (56 blocks), and the paving (`terrain::village_top`) covers that same circle. Past it the ground bends
back to the land over the long ramp. Before this, the paving stopped at a square of 48 blocks, and its corners sat on
the ramp. A probe found 922 columns off the plaza height inside that square on seed 2 and 271 on seed 2026. That
makes the plaza read as sunk, with dirt rims, where the land rises outside it. The seed in the user's screenshot
is not known, so this is the measured cause, not a confirmed match.

Tests: `spawn_pad_is_flat_inside_its_circle`, `village_survives_every_level_of_detail` and
`village_has_no_block_above_its_height_bound` in `tests/core.rs`, plus the paving check in
`spawn_view_is_clear_and_the_paving_shows_at_every_level`.

## Rules that shaped it

- Generation is a function of the offset from spawn and the seed. Nothing reads a neighbouring chunk.
- Everything sits within 40 blocks of spawn, which is the radius the landmark pass already covers.
- Blocks only. Props are block-sized until the engine has a fine-voxel layer. Their lists (`LANTERNS`,
  `FENCES`, ...) are data, so they can move to that layer later.
- The engine's far levels (3+) draw tree canopies only. Village trees and hedges were tried and removed:
  their leaves are not drawn at far levels, which fails `far_levels_draw_the_near_canopy`. Add them back
  when landmarks get a far-level rule.

## Open

- Village trees and hedges need a far-level rule before they come back.
- Lanterns light the scene now: each lantern block gives a warm pool of light with a 7-block reach (`LAMP_REACH` in
  `shader.wgsl`). The light passes through walls and casts no shadow. The pools are not yet judged on the PC GPU.
- Open question for Nathan: should the marble ring and the marble walls be unbreakable? He has not decided.
- Moves to `crates/orvale_core` (the crate exists now). It is on the list of known breaks in `CLAUDE.md`, with the move
  still to do.

## Ring road (village overhaul V2, 8 Dec 2026)

A closed cobbled ring (`RING_R` 21.5, half width 1.2, wobbled like the other roads) runs round the village in front of every door. House paths,
field roads and two short spokes (`SPOKES`) meet it, so every building connects to every other. It is closed on purpose: a world trail runs in towards
the plaza from a direction only the plan knows, and a closed ring is crossed by it wherever it comes from, so the outward road joins without the village
knowing the bearing. Test: `the_ring_road_is_paved_nearly_all_the_way_round`.

## Plaza inlay and the button avenue (V3, 8 Dec 2026)

The disc has a marble inlay: the four axes out from the cairn (from r 7) and a ring at r 8 to 9. The east axis is the button pad's north edge, so the
six shrines read as one arm of the square. The pad's rim is now two-block marble dashes between cobble (solid marble only at the far end), and its west mouth
flares to meet the disc (`PAD_MOUTH_Z`). The shrine geometry and the `buttons::layout` API are unchanged. Moving the shrines onto an arc
inside the disc would need rotated shrines (plates, hit boxes and models are axis-aligned), so it is not done.

## Interiors (V5, 8 Dec 2026)

`interior` in `village.rs` furnishes each house by `use_of` (inferred from its build): cottage (hay bed, table with a lantern, cupboard, hearth), tavern (a bar, tables, stools, upstairs beds),
smithy (bench, stump, ingot rack), barn (hay bales, stall rails), chapel (pews either side of an aisle, altar and lantern). The way in
(door column, two cells deep) stays clear (test `every_house_has_furniture_and_a_clear_way_in`). Pieces are plain blocks for now. Still to do: a staircase to the tavern's upper floor, and slab/stair furniture once the stairs API is used here.

Capture the rooms with `TERRANE_CAPTURE=preset:interior_cottage,interior_tavern,interior_tavern_up,interior_smithy,interior_chapel,interior_barn` (seed 7; the camera stands inside, so the roof does not matter). Shots: `/mnt/project-files/village-overhaul/v5/`.

## The trail gate (V2b, 8 Dec 2026)

World trails arrive from a bearing only the plan knows. `WorldPlan::with_spawn` measures where each trail's centre line crosses a circle of
`APPROACH_RADIUS` (34) blocks round the plaza (`WorldPlan::trail_bearings`) and hands the bearings to the content once per seed
(`SpawnContent::approaches`, default no-op). The village keeps them per seed (`APPROACHES`, a thread-cached read) and lays a cobbled road from
the ring road out along each bearing to 50 blocks, with a gate of two timber posts (`gate_post`, lanterns on top) at 39 blocks, past the fields.
The road is straight (not wobbled) so the posts stand square to it. Test: `every_arriving_trail_gets_a_paved_road_and_a_gate`.
Pictures: `/mnt/project-files/village-overhaul/gate/`. Limit: the road leaves the ring on the bearing measured at 34 blocks, and a trail's last stretch can
bend away, so the road and the trail can meet at a slight angle.

## Layout table (village overhaul, 15 Dec 2026)

Every position now lives in `crates/orvale_core/src/village_layout.rs`: `SLOTS` (nine building lots with role, centre, largest footprint,
door turn), `FARMS` (crop plots, orchard, pasture, pond; each with its gate, ring kind and, for crop plots, a `water` channel), `ROADS`, `SPOKES`,
`FIXED_EXITS` and `WAYMARKS`. `village::HOUSES` reads its centres and turns from `SLOTS`. Other village code builds into these lots and never moves them.

- Farmland: four crop plots (north-west and south-east wheat, south-west and south barley), each tilled dirt with a one-row water channel
  across it. The crop plot kind (`FarmKind::Wheat/Barley`) tells the farm code what to plant. The orchard, pasture and pond stay.
- Four marked exits (west, east, south, north-north-west) always run out of the village on every seed, each with a gate and three waymark cairns
  (cobble, stone, cobble, lantern) so the way out is lit. A world trail arriving within 0.3 rad takes the fixed exit's place; other trails add their own.
- Test: `layout_slots_match_the_houses_and_stay_inside_the_landmark_radius`. Picture: `/mnt/project-files/village-overhaul/layout_top_seed7.png`.
- Not seen in the game or on a GPU; checked with `villagesheet` and the core tests only.

## Four avenues and the corner lots (17 Dec 2026)

The village is laid out on a cross. A marble avenue (3 wide, cobble trim) runs out of the plaza's disc along each axis, from 13 to 40
blocks, over the ring road, and under a marble archway 24 blocks out (piers on the trim, a lintel, a cap and a lantern; `village::arch`).
The avenue is the main street: every house's door faces one, 3 blocks off its axis, and its door path runs straight to the marble.
Houses stand in the four corners the avenues make, in `village_layout::SLOTS` (sizes from the houses thread, 2-block yard each side).

| Corner | Lots |
| --- | --- |
| North-east | chapel (faces the east avenue), smithy (north avenue), miller's house (diagonal, door south) |
| North-west | tavern (west avenue), plaster cottage (north avenue), wheat field, pond |
| South-east | barn (east avenue), timber cottage (south avenue), wheat field |
| South-west | farmhouse (west avenue), small cottage (south avenue), barley field |

- The old orchard, pasture and south barley plot are gone (they stood on the axes); the old spokes are replaced by the avenues. Fixed exits
  are now the four axes (gate posts at 39); world trails merge in as before.
- The market moved east of the south avenue (`MARKET_SHIFT`). Lampposts line each avenue past the arch.
- Props (`LONE_TREES`, bushes, beds) skip anything in `layout::reserved`, and a tree keeps 5 blocks from every lamppost, so no canopy covers a lantern.
- The start view stands on the west avenue at (-19, 0) looking at the fountain.
- Tests: `layout_lots_are_clear_of_each_other_the_farms_and_the_avenues`, `every_avenue_has_its_arch`.
- Follow-up (17 Dec): the avenues end at the gates, 34 blocks out (gate posts at 35), with a short dirt stub beyond, not running on (Nate's note).
  Hedges, bushes and the orchard wear the leaves of the tree the land round the village grows (`village_species`: spruce in snow, pine, marsh and
  maple-spruce, a blossom bush in the cherry hills, oak elsewhere). Lone trees are now a grid of spots thinned by the biome's woodiness (`tree_spots`),
  kept off lots, farms (6 blocks), avenues and lampposts; test `no_canopy_covers_a_lantern`.

## The plaza fountain and the gardens (17 Dec 2026)

Code: `crates/orvale_core/src/village/plaza.rs` (zones table at the top). Nate asked for a fully reworked centre: a fountain of running
water, gardens round it, walled gardens at the sides, stone palettes from the new blocks, better lighting and arches.

- Fountain (replaces the cairn's tiers): a basin (r < 4.5) in a stone brick and polished andesite kerb, a pedestal, a middle bowl at dy 3-4
  with four notches that spill into the basin, a spire and a spout at dy 7 that pours four falls into the bowl. The falls are flowing
  water placed in its settled shape; `the_fountain_water_is_already_settled` runs the engine's flow over it and checks nothing moves.
- Round it: a ring walk (polished andesite rosette) with eight two-seat benches (biome wood stairs) facing the water, four axis walks
  (stone brick spine, andesite sides) continuing the avenues, and four quarter beds (slab kerb, flowers in drifts, low shrubs) with a
  lamp pillar (stone wall post, lantern) at each inner corner. The disc's rim is stone brick with mossy brick.
- Walled side gardens: one in each quarter between the plaza's apron (r 16) and the ring road (r 20), stone brick and mossy walls round
  flowers, open toward the plaza at the diagonal and wherever a road crosses, lanterns on the four corner posts by the avenues. A flower
  strip runs between each avenue's trim and the garden wall, so walking in on an avenue is paving, flowers, then a low wall.
- Avenues and arches: stone brick spine with polished andesite either side (plain `Stone` at coarse levels, was marble); the arches are
  stone brick with mossy brick, stair corbels under the lintel, a polished cap, and a lantern on a chain over the middle of the way.
- Lampposts: the plaza's seven old posts are gone (the pillars and garden posts light it now); eight new ones light the ring road
  outside the gardens. On seed 7 the avenue posts past the arches still find no clear spot (unchanged from before).
- Removed: the square planter, the plank bench, the two rose beds and the four bushes (all inside the new gardens).
- Coarse levels draw the plain blocks: stone, water, grass for the beds and gardens. Flowers, walls, benches and falls are full detail only.
- Captures: script at `/mnt/project-files/village-plaza-overhaul/shots.txt` (seed 7; the plaza is at (-95, 16), ground 53, so the old
  `village_*` presets that assume the origin miss it). Before/after: `/mnt/project-files/village-plaza-overhaul/`.
## Intercropped plots (17 Dec 2026)

Every crop plot is intercropped: its crop rows alternate between two different crops (`Sowing::Rows`, `village::plot_sowing`). The plot's own kind
(wheat or barley) is one of them; the other is picked from the seed and the plot's place among the remaining crops (wheat or barley, carrot,
potato), and which crop leads the first row is picked too, so it is random across worlds and plots but stable for each. Rows are counted over crop rows only
(the path and water rows do not count). A Grower's gap resow takes the crop of the neighbour along the row, so the rows stay intact. Test:
`plots_are_intercropped_and_the_new_crops_turn_up`.
- Follow-up (Nate, 17 Dec): benches moved a block out (two blocks clear of the kerb; beds start at r 8.2); lanterns stand on the garden
  walls (every ~4 blocks of the curved walls plus the corner posts) and the freestanding fence lampposts are gone; every farm gate has a
  straight three-wide paved approach four blocks long (`farm_approach`), so the winding farm road always meets it.
