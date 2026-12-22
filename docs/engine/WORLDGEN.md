# World generation: how the world is made

Status: audit and plan, 30 Nov 2026. Written by the "Expand biomes, terrain and landmarks" thread. Checked against
`main` at `7a5296f` (4 Dec 2026) where a line says so. The baseline numbers are from 30 Nov.
Numbers come from `bench 7` and `worldmap 7` on the Linux build container (release, one thread), not the PC.

## Pipeline

1. **Plan** (`plan.rs`): from the seed, place the spawn plaza at the origin and 7 unique landmarks (`UNIQUE`) in two rings
   (3 at about 600 blocks, 4 at about 1300). Each slot tries 24 candidate sites and keeps the one that suits the
   landmark's `score` (ground height only). Trails link each landmark to its nearest closer neighbour.
2. **Height** (`terrain.rs::base_parts`, `shape`): continents (`cont`, 4 octaves) set the sea-to-land level, hills
   add 24 blocks of relief scaled by `mountains`, and ridged noise adds up to 120 blocks on mountains. Then
   sea-floor relief (within 8 blocks of sea level), the shore profile (land within 6 blocks pulled down to a
   slope), trail levelling, and landmark blending.
3. **Column** (`terrain.rs::column_with`): biome from height, temperature and moisture; top block (sand, stone,
   grass, seabed patches); tree density per biome; grass colour blended from four biomes' grass colours.
4. **Chunk** (`gen.rs`): columns for a 32x32 footprint are cached per (level, x, z). Chunks fill stone, dirt and
   water from the columns, then landmark blocks, then trees (levels 0 to 2) or a far-forest carpet (levels 3 and up).
   Seabed props and foliage sit on top (`seabed.rs`, `foliage.rs`, `village.rs`). Dark village houses have glass in their
   front and side windows (`Block::Glass`, `village.rs`); lit houses keep a lantern in the window. Nothing else places glass.
5. **Caches** (4 Dec): the column cache holds 2,048 sets (`COLUMN_CACHE_SETS`). The tree-column cache is 16 shards
   (`TREE_SHARDS`, #154). Generated chunks are also kept on disk (`gencache.rs`, 8 x 8 x 8 chunks to a file), a cache
   of unedited terrain only: player edits live in `region.rs` and take priority.

Everything is a pure function of the seed and position. `tests/load_order.rs` and `tests/gencache.rs` guard that.

## Landforms and rivers (7 Dec 2026)

The height now reads the climate. `landform.rs` holds the pieces; `memory/decisions/2026/2026-12-07-landforms-and-rivers.md`
has the why and the numbers.

- Climate is warped and broad: biomes about 1.5 times wider, ragged interlocking borders.
- Styles from the climate: plains (low swells), woods (rolling), cold (rough), arid (terraced benches, stone risers),
  wet (marsh flats with pools). Mountains are ridged.
- Rare landforms per grid cell: tors (open grass), buttes (dry), spires (cold, high), lakes (lowland).
- Rivers: streams (narrow, fordable, many) and great rivers (wide, deep, lake pockets, few), cut to below the sea so
  the sea fills them. Valleys widen on higher ground; the carve fades into the ranges by the mountain mask.
- Trails ford rivers on a causeway; the plan routes trails on `coarse_height`, which leaves rivers and landforms out.

## Rivers and lakes above the sea (7 Dec 2026, later)

Water now has a level per column (`Column.water`, `Surface.water`): the highest block that holds water. The sea is
still 47. `memory/decisions/2026/2026-12-07-stepped-rivers.md` has the why.

- Superseded the same day by the drainage network below: the envelope levels, `RiverCut.centre` and the noise-line
  rivers are gone. `water_top` still rounds a level down to a multiple of `WATER_STEP` = 2 over the sea, and the carve
  is still banks `BANK` = 1.5 over the level and a bed half a block under the top block's middle minus the depth.
- Each step gets a short fall: the lower column's `fall` is how far the wet neighbour's water stands over it, and
  `add_falls` stacks flowing water there (full blocks, amount 7 on top): the state the fluid rule settles to.
  A dry bank beside higher water is raised to that water's top, so no river spills sideways once an edit wakes the
  fluid. Generated rivers are a fixed point of the fluid rule (`tests/river_fluid.rs`).
- Level 1 takes the highest water over its four fine columns and tops a wet cell at the water. Coarser levels take the
  highest water in the 3 x 3 window. Plants, trees, sand, seabed props and water depth all read `water`, not `SEA`.
- Tests: `tests/rivers.rs` (banks hold, falls at most 2, falls are flowing water, lakes are flat).

## Rivers as a drainage network (7 Dec 2026, later still)

Nathan's screenshots showed water that did not read as natural: a pillar of water standing over a forest, canals
crossing at right angles, parallel river pairs, strips of water on terrace edges, pond fields and a white rim round
every lake. `memory/decisions/2026/2026-12-07-drainage-rivers.md` has the causes and the why.

- `rivernet.rs` (graded drainage, 12 Dec 2026, `memory/decisions/2026/2026-12-12-graded-valleys.md`): nodes on a
  jittered 32-block grid carry `coarse_height`. Each drains to its steepest lower neighbour. A pit spills by a
  priority flood (`spill`, up to 8 nodes and 320 visits) to the first node whose path reaches the sea, so 94 to 100% of
  river nodes reach the sea; the pit either fills to a lake (`LAKE_CHANCE`, or when the fill is deep) or is breached up
  to 6 blocks. `acc` counts the nodes draining through a node (pits that jump in included), capped at 220. From 4 a
  node carves a dry gully, from 12 it carries a stream, from 110 it is a great river.
- Levels are graded from the sea up: the bed rises 0.32/sqrt(acc) per block (0.015 to 0.2), at least 2.5 under the
  node's ground, at most `Site::cap` under it (4 in lowlands, about 22 in mountains, up to 60 in dry high country).
  The river below always stays lower, so water never runs uphill. A steep wet stretch steps down in pools with falls of
  up to 6 (`seg_level`, `FALL_STEP`).
- Water never stands over a lower valley's floor (13 Dec 2026, `memory/decisions/2026/2026-12-13-river-floor-cap.md`):
  `landform::river_under` caps a channel's level and lip at the valley floor under the column minus `BANK`. Where
  another river's valley has cut the land under a stream, the stream comes down to that floor in small steps along
  the valley side instead of standing in a tall column held up by stone banks. `TERRANE_RIVER_CAP=off` restores the old
  levels. Falls only come from real height differences; no stream is raised on purpose.
  Where the cap pulls the water down, the channel narrows to a 1-block-half creek (`CASCADE_HALF`), so a river
  coming down a valley side is a narrow cascade, not a full-width staircase of 2-block terraces. A stepped stretch
  (pools and falls, `Seg::steps`) narrows to a half-width of at most 2.5 (`STEEP_HALF`, or half its own if wider), so a
  big river coming down a steep reach is a cascade, not a staircase of wide flat spillway steps (13 Dec 2026).
- River shapes (13 Dec 2026, `memory/decisions/2026/2026-12-13-river-shapes.md`, toggle `TERRANE_RIVER_SHAPES=off`):
  wet segments on flat lowland meander (one S-bend per segment, up to 20% of its length sideways, `rivernet::meander`);
  a great river near the sea over a flat coast (land one node up under sea + 8) splits into a delta: on the segment one
  node up from the coast's last node (the last one is often only 20-30 blocks long), up to four distributaries fan out
  (an inner pair at 13-22 degrees, an outer pair 21 degrees wider, `delta_apex`, `DELTA_TURN`, `DELTA_FAN`), each
  running until it ends 10 blocks out in the sea (`DELTA_PAST`) or is left out when no open sea lies within 72 blocks (open = the sea goes on 48 blocks past the first sea point, `open_sea`, so no fan into a sea-level pond; `TERRANE_DELTA_OPEN=off` reverts, 13 Dec 2026); on wet lowland (marsh) 45% of segments braid
  round an island (a side channel bowing off and rejoining, both sides on a great river). Side channels are
  `Features::extra`, half as wide, and take the other river class so `sample` sees both. No meanders or braids where
  the river is within 2 of the sea's level (they left flush bars at the coast). About 9-13 deltas per 3.2 km square.
- Inland fill (13 Dec 2026, OFF by default, `TERRANE_INLAND_FILL=on` turns it on; Nate chose it, then the PC load cost about 9%): any ground under 47 used to be sea, so
  low country had round sea-level pools that rivers ran through or ended in. `inland_fill` lifts ground under the sea
  to SEA + 0.5 where no open sea lies beyond it: `open_sea_at` casts 12 rays from each 8-block grid point and wants
  sea at 24, 64 and 128 blocks along one of them; the four corners round a column blend. Fine height and
  `coarse_height` fill dips up to 6 deep (`DIP_MAX`, fading over the last 4); `drain_height` fills up to 40
  (`DRAIN_DIP_MAX`), so the drainage network runs on through a deeper pool to the real sea and the pool becomes a lake
  on the river.
- Spring heads (13 Dec 2026, toggle `TERRANE_SPRING_TAPER=off`): the first wet segment below a dry gully
  (`Seg::spring`) starts as a trickle: over its first 60% the water's half-width grows from 0.45 (`SPRING_HALF`) and
  the channel's sloping edge (`Near::taper`, 2.5 blocks past the half-width elsewhere) from a fifth of its usual
  reach, so a stream no longer begins as a round 5-wide pool. Only the water narrows; the valley floor is unchanged.
- Mountain knolls (13 Dec 2026, `memory/decisions/2026/2026-12-13-mountain-knolls.md`, toggle
  `TERRANE_MOUNTAIN_KNOLLS=off`): after the valleys are carved, `mountain_knoll` adds +-10 blocks of 2-octave fbm
  (about 14-block features) on high mountain ground, so wide valley sides and slopes break into knolls and hollows
  instead of long even terrace rings (the "curved terraced bowl" at seed 7 near 1420,-1224 is a valley side carved
  smooth by `rivernet::sample`). None within 4 blocks of a channel (`KNOLL_CLEAR`, full by 16), on trails, round the
  spawn plaza (`SPAWN_VALLEY_FADE`) or under sea + 12. It does not touch `base_parts`, so trail routing and river
  levels are unchanged.
- Valley depth is capped (13 Dec 2026, `memory/decisions/2026/2026-12-13-valley-depth-cap.md`): Nate saw 80-105
  block walls and smooth bowls. Two causes. `sea_cap` pulled every river within 12 drainage steps of the sea down to
  sea + 0.6 per step, whatever the land, so on a high coast beds sat ~100 under the land; it now never goes deeper
  than `cap_at` under the node's ground (the river comes down to the sea in falls where the land does). And a
  segment's floor cone was cut off at its box edge (`Seg::reach`) where the land stood higher than the cone reached:
  `sample` now keeps each floor within `Seg::cap` of the land under the point (known from `shape`'s floor cap), the
  allowed depth falling to nothing at the box edge, so the side meets the land before the box ends. Valley walls vary
  35% either way in steepness over the land (`SIDE_NOISE`, `side_noise`), so no valley is a perfect bowl. The side's contours also wander up to 6 blocks in and out (`SIDE_JAG`, spurs and hollows about 25 blocks apart, none on the flat floor), so a valley head is a ragged hollow, not a round amphitheatre of even one-block terrace rings (PC look, 13 Dec 2026). Steep steps
  (6+ blocks between neighbours) at seed 7 near 1200,-1200: 0.51% of land on main, 0.07% now, 0.15% with
  `TERRANE_VALLEYS=off`; 20+ block steps 2411 to 0.
- Valleys: every segment, wet or dry, has a floor at its bed plus a bank, flat across a plain that widens in the
  lowlands, then rising `Site::wall` per block (0.6 to 2.7, steepest in dry country). `sample` returns the lowest floor
  and `landform::carve_valley` cuts the land down to it with a rounded rim (`VALLEY_ROUND`), never taking dry land under
  the sea. Round a mountain spawn plaza the valleys fade out over 160 blocks, and in the mountains the old channel
  shoulder keeps only a 4-block bank (both for the coarse-level seams). `TERRANE_VALLEYS=off` skips the carve.
- A segment is a Hermite curve through the main stem's nodes plus a small seeded bend, so rivers turn smoothly and
  tributaries join at a node, at an angle. `landform::river` adds a 9-block warp for meanders.
- Lakes: filled hollows only, sized by the flood's visits (10 to 64 blocks), with a lobed shore, a rim and a bed 6 to 18
  deep. None within 170 blocks of the origin (the plaza).
- Water stands only in a channel (`channel > 0`) or a lake. Everywhere else `Surface.water` is the sea's, so a dip
  beside a river stays dry. Just outside a channel a levee lifts the ground to a block over the river's water.
- `Surface.water_near` is the water top of a channel or lake within a few blocks. Level 1 reads it to find narrow
  channels between its centre samples.
- Wet lowland pools are fewer and broader (`base_parts`, pond noise at 0.009).
- Water foam is drawn only at the sea's level (`water.wgsl`), so rivers and lakes above it have no white rim.
- Cost: cold gen plus coarse water depths of the seed-7 view, 33.43G instructions before, 33.34G after. Segments and
  lakes are memoized per node and gathered per 128-block square.
- Tests: `tests/water_banks.rs` (no water more than a step over a dry bank, no two water surfaces side by side more
  than two steps apart, the old icicle spots included).



Every noise field is `seed ^ SALT`, with a salt named in `crates/terrane_core/src/salt.rs`. Fields inside one
feature add `fbm` octave offsets (`i * 7919`), so a salt only has to differ from the others in its feature.

Found in the audit, and their state on 4 Dec:

- `LANDMARK_TREE_ROLL` (0x56) was used for two rolls: the landmark forest edge at block (x, z) and a tree cell's
  keep roll at grid cell (gx, gz). **Fixed.** The tree keep roll now uses `TREE_KEEP` (0x57, `gen.rs`). `LANDMARK_TREE_ROLL`
  is used only for the landmark forest edge.
- `VILLAGE_ROCK` (0xF10) and `FOLIAGE_PATCH` were both 0xF10. **Fixed.** `FOLIAGE_PATCH` is 0xF17.

Both were fixed in the biomes change, since fixing them changes trees and foliage everywhere. Changing the scheme itself
(for example a hashed sub-seed per feature name) changes every world; that still needs Nathan's OK and is not done.

## Continents (21 Dec 2026, `TERRANE_CONTINENTS=on`, off by default)

A second layout in `continent.rs`, behind a toggle until it has been walked on a real GPU. Off, the world does not use it.

- One continent per 7000-block cell (85% of cells; the origin always has one), stretched along its own axis, with the
  coast bent by warped noise. Ocean is about 60 to 75% of the map. There are no boats: other continents are reached by
  swimming, and the starting continent holds every biome and landmark (checked on seeds 7, 2026 and 1).
- Relief: coastal plain rising inland, plateaus with cliff edges, long ridged mountain ranges, 30-block cliff steps on
  much of the raised ground, broad valleys through the high country.
- Calderas: at most one per 1700-block cell, a rim 75 to 130 blocks over a flat floor, two ragged gaps, snow on the rim.
- Gorges with sheer walls; where rock is left across one, `continent::underpass` gives the air under it and
  `gen.rs` hollows it on levels 0 and 1. Coarser levels draw the rock solid.
- Climate: latitude (north, -z, is cold; one cycle per 14000 blocks), damp coasts, rain shadow east of a range.
- Not done: rivers often fill gorge floors; no test walks a gorge end to end; LOD seams unchecked with it on.

**Second pass (22 Dec 2026).** Ranges are a ridge with a few summits, spurs and downhill gullies; rock shows in tilted
beds; gorges keep stony, treeless floors. Cliffs get real three-dimensional form in `cliffs.rs`: wherever the ground
drops 14 blocks or more within 18, blocks are added over the drop (brows, broken blocks, stalactites) and eaten out of
the face under them. It runs on the two finest levels of detail only, so distant cliffs are smoother. It reads ground
heights on a world-aligned 3-block grid, so chunks agree in any load order, and it stays 700 blocks clear of the origin.
Near cliffs, chunk generation costs about 2.3 times as much (software box, seed 7, 864 chunks: 1.1 s to 2.5 s).

**No floating rock.** After the blocks are shaped, `cliffs::joined` keeps each column's unbroken ground, any upright
run of 40 blocks or more (a mountain over a wide hollow stands on walls further than the limit), and every
solid cell at most 31 face-to-face steps from it, and removes the rest. The limit is what makes it safe for chunks: a
path that short stays inside the nine column sets round the one being built. Cost at three cliff sites (seed 7, 864
chunks, software box): 2.2 to 2.7 s before, 3.0 to 3.9 s after, against 1.1 to 1.4 s with cliffs off.

**Third pass.** The beds (`continent::bed`) vary in thickness, fade out, step at upright joints and leave calm
patches, so faces no longer read as ruled stripes. Lips and hollow roofs have saw-toothed edges, faces are bitten a few
blocks deep between the hollows, stalactites are cones in clusters, narrow slots get no lip, gorges are wider, and
`cliffs::trim` takes out one-block webs and fins of overhanging rock.

## Dead code removed (PR 1)

- `terrain::BIOME_COUNT`: unused. Removed.
- `Chunk::is_uniform`: unused. Removed.

Nothing else public in `terrane_core` is referenced only once. Clippy had 2 warnings left in this crate, in
`plan.rs` and `bin/bench.rs`, both older than this thread.

## Baseline (PR 1, seed 7, 30 Nov)

| Measure | Value |
| --- | --- |
| `bench 7`, generate, no cache, 2744 chunks in view | 2.50 s, 1097 chunks/s |
| mesh with seams | 4.60 s |
| coarse-first build, levels 0 to 4 per chunk | 0.90, 1.46, 1.48, 2.33, 7.41 ms |
| `worldmap 7` biome share | Ocean 22%, Beach 8%, Meadow 28%, Forest 12%, PineForest 9%, Autumn 3%, Desert 3%, Snow 15% |

Level 4 (16-block cells) costs about 8 times level 0 per chunk, so the far view is where generation time goes.
Since then the meshing is batched on several threads (`mesher.rs`, #147, #152); see PERFORMANCE.md for the 4 Dec numbers.

## Regression check

PR 1 changes no output. It was checked by:

- `worldmap` PPM output for seeds 7, 2026, 1 and 2 is byte-identical to the build before the change (`cmp`).
- `bench 7` quad and byte counts are identical (825785 quads, 15609250 chunk bytes).
- `cargo test --release -p terrane_core`: all suites pass.

## Weak spots (honest list)

1. **Biomes are too alike.** Meadow, Forest and Autumn differ mostly by tree density and a grass tint. There is no
   bare high ground, no wet lowland, and no dry grassland apart from Desert. Snow is chosen by temperature, so
   mountains show as snow or grass with no rock. *PR 2 added highland, marsh and steppe (below), which covers part of this.*
2. **Mountains are only height.** Ridged noise raises land up to 120 blocks, but the surface does not change with
   it beyond "above 90 is dark stone" on steep slopes.
3. **Oceans were flat.** (Done in PR 3: basins sink up to 12 blocks with shelves between, and a few islands rise from
   the deep water. Coast unchanged.)
4. **Landmarks ignore terrain features.** Each slot is a fixed ring sector, the choice is by ground height only,
   and no landmark is placed near a ridge. Watch towers and obelisks want high ground but score it only up to 120.
5. **Far generation is the cost.** `shape()` loops over every landmark and `trail_distance` over every route on
   each call; `base_parts` runs nine fbm calls. Level 4 chunks cost 7.4 ms each (30 Nov).

## Biomes after PR 2

Eleven biomes (the `Biome` enum has 11 variants on 4 Dec). The three new ones use blocks the palette already has, so no block was added:

- **Highland**: above 70 blocks, dry (moisture under 0.45), and not snow. Stone scree patches on WornGrass, spruce scattered thinly.
- **Marsh**: under 12 blocks above the sea on wet, gently sloped ground. PineGrass with clay mud patches, willow stands.
- **Steppe**: warm and dry, between meadow and desert. The grass block in olive colour (the olive blocks were retired 8 Dec 2026), sparse acacias.

Their grass colour fades in over wide height and moisture ramps (Marsh over 24 blocks, Highland over 16). A narrow
ramp gave 64-level jumps between neighbouring blocks, which `grass_color_changes_gently_across_biome_borders` catches.

Shared salts are fixed in the same change, since every world moves anyway: the tree keep roll now uses `TREE_KEEP`
(0x57) and foliage patches use `FOLIAGE_PATCH` (0xF17).

Known weak spot: marsh patches look speckled on the top-down map. The clay patches are a fine noise; a larger
scale or a rule that keeps clay near the water would read better.

## Plan (PRs in order)

1. **Audit, seed registry, dead code** (PR 1). Output identical. Done.
2. **Biomes** (PR 2): highland, marsh and steppe, with shared salts fixed. Done.
3. **Terrain** (PR 3, #88, open on the branch): ocean basins, shelves and islands. Valleys were tried and dropped: carving them from
   value-noise contours made closed rings across the ranges. Valleys need a flow-based method (erosion-style), a later decision.
4. **Landmarks**: place by terrain (watch towers and obelisks near ridges, lighthouse at a cape, ring in a valley),
   with a random choice among several sites per slot. Each stays unique. Changes the world. Not started.
5. **Seed scheme**: decide with Nathan whether to move to hashed per-feature sub-seeds (the collisions are fixed in PR 2). Not decided.
6. **Speed**: profile level 4, cache per-landmark bounds, cut fbm calls in `base_parts`. Each change must keep the
   bench at or below the baseline above. *Partly done on 4 Dec, output unchanged: batched meshing (#147, #152), sharded tree
   cache (#154), bit-identical chunk, water and noise changes (#162). Level-4 cost and the fbm count are not re-measured.*

Every PR that changes the world reports the bench numbers, a `worldmap` for the seed, and captures.
