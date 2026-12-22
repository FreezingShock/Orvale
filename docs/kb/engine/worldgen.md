# World generation (`terrane_core`)

## Purpose

Turn a seed into terrain, climate, biomes, trees, sea floor and landmark blocks, one column or one chunk at a time. Any
chunk at any level of detail can be built on its own, in any order, and always comes out the same. The long-form
explanation with numbers is `docs/engine/WORLDGEN.md`. This file is the code map.

## Key files and entry points

- `crates/terrane_core/src/plan.rs`: `WorldPlan`, computed once from the seed before any chunk exists. Places the spawn
  landmark at the origin and the other landmarks (`UNIQUE`, seven kinds, each once per world). `WorldPlan::new`,
  `with_spawn` (the game passes its own spawn content), `rim_distance`, `tree_allowed`, `trail_distance`.
- `crates/terrane_core/src/terrain.rs`: `base_height` and `base_parts` (continents, hills, ridges, warp), `Terrain::height`,
  `Terrain::column` and `column_with` (one column: height, `water` level, `fall`, `low`, top block, biome, tree
  density, grass colour). `Terrain::surface` gives height, trail and water level; `envelope`, `level_at`,
  `river_level`, `lake_level`, `lake_allowed` and `water_top` pick water levels above the sea.
  `Biome` (11 variants: Ocean, Beach, Meadow, Forest, PineForest, Autumn, Desert, Snow, Highland, Marsh, Steppe).
  `grass_for` maps a biome to its ground block. `MAX_TREE_DENSITY` is 0.95.
- `crates/terrane_core/src/landform.rs` (7 Dec): climate (`climate`, warped, broad), terrain styles (`styles`: plains,
  woods, arid, wet, cold), `ridged` mountains, `terrace`, rare cell landforms (`tors`, `buttes`, `spires`, `lake`), and
  rivers (`river` gives the nearest great river's and stream's `RiverCut`s from `rivernet`, `carve_river` applies them
  with their levees). `rivernet.rs`: the drainage network (nodes, priority-flood pit spill, `acc`, graded levels, segments with steps, valley floors from `sample`, pit lakes). `base_parts` returns `BaseParts`; its
  `extra` (terraces and landforms) is left out of `coarse_height` so trails route over smooth ground.
- `crates/terrane_core/src/gen.rs`: `Generator` (`columns` for a 32 x 32 footprint, cached; `generate` and
  `generate_exact` for a chunk; `build` is the body). `landmark_block` and `landmark_cell` sample landmark content
  into a chunk. `tree_column` gives the exact ground under a tree candidate. `plant_trees` and `far_carpet` plant trees
  (levels 0 to 2) or a leaf carpet for far forest (levels 3 and up).
- `crates/terrane_core/src/tree.rs`: `Species` (9: spruce, oak, birch, maple, acacia, willow, palm, bush, sapling),
  `choose(biome, ground, roll)`, `grow(tree, put)` (a tree as data, in world coordinates). `MAX_REACH` = 6 (the planting
  margin), `MAX_HEIGHT` = 18.
- `crates/terrane_core/src/foliage.rs`: `Plant` (5 kinds), `spot` (which plant grows on which column), `sprite`.
- `crates/terrane_core/src/seabed.rs`: `water_depths` (border corners exact, coarse insides from the generated columns; `TERRANE_EXACT_WATER_DEPTH=1` samples all), `props` (rocks and seagrass on the sea floor), `shape`.
- `crates/terrane_core/src/salt.rs`: every sub-seed salt, named. A new noise field or roll takes a new salt here.
- `crates/terrane_core/src/noise.rs`: `hash`, `rand`, `value`, `fbm`, `perlin`, `smoothstep`. Seeded, identical on every
  machine.
- The game supplies the spawn landmark's content and the ground plant rules from its own crate (`crates/orvale_core/src/`,
  see `game/village-seasons-sea.md`). They are passed in through `content.rs` (`SpawnContent`, `PlantContent`).

## Data flow

seed -> `WorldPlan` (landmark sites, trails, spawn ground flattening)
-> per column: `Terrain::height` -> `column_with` -> `Column` (cached per footprint in `Generator::columns`)
-> per chunk (`Generator::build`): fill stone, dirt, water from the columns; then landmark blocks near the chunk;
then trees (levels 0 to 2) or far carpet (levels 3+); then seabed props and ground plants (game hooks).
Output: a `Chunk` (see `world-and-chunks.md`).

## Invariants and gotchas

- Generation is a pure function of seed and position. Never read a neighbouring chunk. Tests `tests/load_order.rs`
  and `tests/gencache.rs` guard it.
- Every noise field and roll is `seed ^ SALT` or a `SALT`-derived value. Changing one `salt.rs` value changes the world
  for every seed and clears the chunk cache. Do not edit one casually.
- A new biome needs changes in four places, or main breaks: `terrain.rs` (enum, `grass_for`, top block, tree density,
  colour ramp), `tree.rs`, `foliage.rs`, and `gencache.rs` (`BIOMES` and `biome_table_lists_every_biome`). See `docs/pitfalls/worldgen.md`,
  "Biomes".
- Trees: a candidate must stay within `MAX_REACH` of the chunk, or its canopy is cut at the chunk edge.
- Coarse levels sample a landmark at each cell's centre. A one-block wall or roof can vanish at levels 1 to 3, so
  `gen::landmark_cell` takes the topmost landmark block in the cube. Paving on a column goes through `terrain::column_with`.
- A high-ground rule must not override the moisture rule. Check a biome rule's share with `worldmap` before merging.
- Sea level is `SEA` = 47 (in `lib.rs`). Water is an ordinary block; the renderer draws it in its own pass.
- Landmarks each exist once. Spawn is at the origin. Terrain is endless.

## Performance mechanisms and toggles

- `Generator::columns` caches column sets per (lod, cx, cz) in a locked map with a fixed capacity (`COLUMN_CACHE_SETS`,
  2,048 sets per the existing doc). A chunk stacked above the same ground reuses them.
- Tree-column lookups are sharded across `TREE_SHARDS` locks by position.
- The far levels plant one leaf carpet per forest column instead of every tree. Full trees at far levels cost about 6x
  the generation time (`docs/pitfalls/worldgen.md`).
- The `exits` flag in `build`: `generate` may take cheap early exits; `generate_exact` never does (`Generator::build`).
  The exact cases are inferred, so read `build` before relying on one. A test proves the exits change nothing.
- The noise hash is bound by 64-bit multiplies, not memory. A per-thread noise-corner cache was measured no faster
  (`docs/pitfalls/worldgen.md`, 4 Dec).
- Measure with `bench`, `parbench` and `worldmap` (`crates/terrane_core/src/bin/`).

## How to test

- `cargo test --release -p terrane_core`: `tests/noise.rs`, `tests/salt.rs`, `tests/load_order.rs`, `tests/foliage.rs`,
  `tests/water_levels.rs`, `tests/gencache.rs`.
- `cargo run --release -p orvale_core --bin digest` before and after any generation change. Equal lines mean the world did not
  change. Seeds 7, 2026 and 1 are the usual baselines (`docs/engine/WORLDGEN.md`, Regression check).
- Pictures: `cargo run --release -p terrane_core --bin worldmap -- 7 <out>` and `--bin treesheet`.

## Related decisions

- `memory/decisions/2026/2026-11-30-named-salts.md`
- `memory/decisions/2026/2026-11-30-tree-density-noise.md`
- `memory/decisions/2026/2026-11-30-biome-blend.md`
- `memory/decisions/2026/2026-11-30-three-new-biomes.md`
- `memory/decisions/2026/2026-11-30-coarse-canopy-leaves-win.md`
- `memory/decisions/2026/2026-11-30-ocean-basins-not-valleys.md`
- `memory/decisions/2026/2026-12-04-meadow-copses.md`
- `memory/decisions/2026/2026-12-05-village-autumn-biome.md`
- `memory/decisions/2026/2026-12-07-landforms-and-rivers.md`
