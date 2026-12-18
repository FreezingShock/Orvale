# Garden: one terraced island, entry on the south edge (18 Dec 2026)

## Made
- Replaced the eight satellites and flat disc with ONE island (radius about 205, border 256): value-noise coast, a bowl at y 64 stepping up to 2 blocks per plot toward the rim, a north rock rim with cliffs and spires (up to about y 120), plots flat per tile, paths take the lower neighbour. Columns now carry `top`.
- Entry on the south edge: `SPAWN` = `RETURN_PORTAL` = [0,68,198], clear 3 around and 12 blocks inward, `FACING` north, notice board beside the pad. Plaza at the centre is gone.
- Floats use only + - * / floor sqrt, so Windows and Mac agree.
- `bin/gardenmap` shades by height.

## Verified
- 15 unit tests (`cargo test --release -p orvale_core garden_layout`): determinism, arrival, clear line, border and height range, step <= 2, one connected island, zones, hooks. Looked at the top-down picture (/mnt/project-files/garden-map/island_topdown_v2.png).

## Not verified
- Not seen in 3D. Memory cost of about 135k columns with deep undersides is unmeasured (same budget as main world to be checked on the PC).

## Next
- Water: rivers, aqueduct, ponds, waterfalls off the edge. Buildings: windmills, barns. Custom hand-shaped trees. Stairs and bridges between terraces.

## Update: organic land, water (same day)
- Nate: no grid; terraces, gardens and paths must be organic and varied in height. Replaced the 10-grid plots with warped Voronoi fields (about 38 blocks, ragged tiers by distance), 1-block terraces that follow contours (`raw_h` terraced by `ground_h`), a winding avenue from the entry, path and verge bands along field edges, crop rows that run along x or z per field.
- Water: four ponds with sand banks and raised rims, a flat aqueduct on piers from a spring in the north rim round the west side to a waterfall off the south-west coast (`canal_cell`, `AQUEDUCT_Y` 84), cut through rock where the land is higher.
- Pitfall: `canal_end` once called `column`, which called `canal_end` inside a `OnceLock` init: a deadlock that hung the map tool. It now uses `edge_r` only.

## Not verified
- Terrace look, pond containment in game, aqueduct arches and the waterfall (a static column of water blocks: depends on how the game treats water blocks) are unseen.

## Update: buildings
- Five hand-placed buildings (`BUILDINGS`): three windmills (tapered stone and plank tower, thatched cap, four sails of fence arms and birch cloth) and two barns (planks, trunk corners, gabled thatch roof, wide south door, hay). Each site is levelled and blended into the land (`ground_h`), zone `Building`. `gardenmap --elev cx cz out.ppm` draws a south view; looked at it for one windmill and one barn.
- Not verified: block look in game, barn gable from the side.

## Update: wild coast, old oaks, mountain transition (Nate 01:13 UTC)
- `Zone::Wilds`: a 24-38 block band along the coast is grass with weeds, bushes, flowers, boulders and brambles: no farmland. ~25 hand-shaped old-growth oaks (`trees()`, 16-block jittered grid, 3x3 trunk with flared roots, four bending limbs, gappy crown) stand in it; read with `tree_positions()`.
- Mountains: foothills (`Zone::Foothill`, grass thinning to scree with boulders) climb 6 blocks before cliffs that rise in 3-block ledges from the real ground, with grass patches on ledges. Mountains only where the north threshold allows (`rock_score`), the south stays open coast.
- `cell_in(&Column, x, y, z)` is the cheap way to read a whole column: call `column` once.
- Not seen in 3D. Part 2 (field variety, fences, more buildings and scarecrows, more terrain variation) comes next.

## Update: field variety, more buildings, terrain (Nate 01:13 UTC, part 2)
- Fields come in three sizes (24, 38, 54 blocks) in broad patches with a hedgerow path where patches meet; paths and verges are narrower between small plots. New field kinds: sunflower beds, stubble with hay bales (both `Zone::Fallow`), flower meadows; some fields get plank fences (with gaps) and some hedges. Scarecrows are more common (every ~29th cell of crop fields, in sunflower and stubble fields too).
- Buildings now ten: 4 windmills, 2 barns, 2 grain silos (round, thatched dome), 2 open sheds. Terrain gets winding ridges and knolls on top of the hills.
- Not seen in 3D.

## Update: split into modules (so threads do not collide)
- `garden_layout.rs` became `garden_layout/` with `mod.rs` (constants, hooks, noise, terrain height, `column`, tests) and `mountains.rs`, `underside.rs`, `water.rs`, `trees.rs`, `buildings.rs`, `fields.rs`. No behaviour change (28 garden tests pass). Mountains and snow, underside and water threads each own their file; `mod.rs` `column`/`overlay` ask each module in turn.

## Update: trees everywhere, central green (Nate 01:30 UTC)
- `trees.rs` rewritten: five species (giant old oak, medium oak, birch, foothill pine, fruit tree) from five sources: six giant oaks round the central green, old oaks on the coast, a tree-lined avenue (alternating sides every 9 blocks), copses round every building, and an 8-block jittered scatter by ground type. Trees keep clear of building sites and the arrival line. A per-column cache keeps `cell_in` cheap.
- Central green: a Great Barn (17x11, loft, double doors, hay, lanterns) at (0,-12), a well with a thatched roof at (12,8) with four lamp posts, cobble apron, giant oaks round it. `details.rs` adds lamp posts along the avenue.
- Fields: some get low cobble walls as well as fences and hedges.
- Not seen in 3D.
