# Worldgen, biomes, landmarks and trees

Read when you touch generation, a biome, a landmark or the spawn ground. Rules for every change are in `CLAUDE.md`.

## How to work here

- Read `docs/world/TERRAIN.md` and `PLACEMENT.md` for terrain or placement work.
- Run `cargo test --release -p terrane_core` and check far levels as well as level 0.

## Pitfalls

- **Generation must not depend on load order.** Never read a neighbouring chunk while generating. Plants and props come from the seed and their own column (`placement.rs`); tests check this.
- **A speed change that must not change the world needs a digest.** Compare seeds 7, 2026 and 1 before and after (`docs/kb/engine/determinism-and-gencache.md`). The digest covers only the spawn area.
- **Changing generation code also clears the chunk cache.** `gencache::SOURCES` hashes the files that decide the blocks of
  a chunk, so a new module that `gen.rs` reaches must be added there. `tests/gencache.rs` fails if one is missing. Colour
  edits in `block.rs` also clear it (colours share the file); a cold load then costs about 2.5x a warm one for that run.
- **The spawn ground is forced to at least SEA + 6.** On coastal seeds the land around sits 10 to 19 blocks lower,
  so the plaza stands on a plateau with a cliff edge (seeds 2, 8, 21, 29 in a scan). Blend the land over a long ramp
  (`Kind::blend_outer`) and scan seeds (1 to 40) for the step at 55 blocks before changing a blend.
- **Landmark props do not reach far levels.** Leaves placed by a landmark are missing from levels 1 and up, which fails
  `far_levels_draw_the_near_canopy`. Keep canopies out of landmark props until far levels draw them.
- **Coarse levels never sample a layer that sits at an odd height.** Landmark blocks are sampled at each level's
  cell centres, so the spawn plaza's ground layer (`dy` 0) was missing at levels 2 and up, and the column top showed
  through (sand or dirt). Set the paving on the column (`terrain::column_with`, via `village::surface`) instead.
  Check with a probe at each level before changing a landmark's ground.
- **A square cut into a ramp reads as a pit.** The paving stopped at a square of 48 blocks, but the ground only
  flattens out to 40 blocks, so the corners sat on the blend ramp and the plaza looked sunk with dirt rims (seeds 2
  and 2026 had 922 and 271 columns off the plaza height inside the square). Make the flat area and the paving use the
  same circle (`Kind::blend_flat`, `terrain::village_top`).
- **One sample per coarse cell loses anything thinner than the cell.** A one-block wall or roof misses the sample
  point at levels 1 to 3. Give a coarse cell the topmost landmark block found in its cube (`gen::landmark_cell`).
- **Trunks showed through canopies at levels 1 and 2.** Trees wrote wood first and kept the first block in each coarse
  cell, so a trunk held its cell and the leaves beside it were lost. Leaves now take a coarse cell over wood
  (`plant_trees`, the `over` layer). After a tree change, check `treesheet` at level 1 for dark trunk spots in the canopy.
- **Full trees at far levels cost about 6x the generation time.** Each far chunk planted every tree at full size. Far
  levels now draw one leaf stack per forest column (`far_carpet`). Measure with `bench` before adding any per-tree work
  that runs in every chunk.
- **Tree candidates must stay within `MAX_REACH` of the chunk.** A canopy wider than the planting margin is cut at the
  chunk edge. Keep species within `tree::MAX_REACH` and check with the species test.
- **A new biome must be added in four places, or main breaks.** `terrain.rs` (enum, `grass_for`, top block, tree
  density, colour ramp), `tree.rs`, `foliage.rs`, and `gencache.rs` (`BIOMES` and the exhaustive
  `biome_table_lists_every_biome` test). PR 82 merged green on a branch cut before the cache's biome table existed,
  so main broke after the merge (fixed in PR 85). Rebase on current main and run `cargo test --release -p terrane_core`
  before merging a biome PR.
- **A high-ground rule must not override the moisture rule.** Highland was "above 70", which turned forested hills
  into bare grey stone (about 10% of seed 7). It now needs dry ground too. Check a rule's share with `worldmap`
  before merging.
- **Digest only covers the spawn area.** Seed digests (±3 chunks around spawn) stayed equal after a change that altered tree wood ids; the change was real (36 sideways-log palette entries within ±10 chunks of origin, seed 7). Checked by a test that counts ids outside the digest area. Instead: After a block-id change, add a test that counts the new ids in a wider area as well as running digest.
- **New relief in the raw height breaks trail grades.** Adding mountain crags to the raw height made tests/trails.rs fail (seed 7 grade 2.59). Trails route over the raw height. Instead: Put new relief in landform extra, which trails route round and shape levels. Then run the trails and lod_match tests.
- **LOD seam limits move with terrain detail.** Crags on mountains raised the seed 2026 level-1 mismatch from 1854 to 2581 (seeds 7 and 1 stayed under limit). The limit was moved in tests/lod_match.rs. Instead: Record the new per-seed numbers in the test comment, move the limit with a reason, and check LOD seams on the GPU (the headless run cannot see them).
- **Per-block noise steps can break the gradient test.** A 0.07-frequency fbm changes about 0.1 per block; a smoothstep on it jumped 95 units between neighbours and failed the grass-gradient test. The test caught it before merge. Instead: Keep a colour field's frequency at 0.025 or lower, or ramp it over 0.3 or more, and run the grass gradient test (core.rs) after any colour noise change.
- **Wider sink under lake water breaks river settling.** Sinking every dry block beside any wet cell changed 9 cells in a_loaded_river_is_already_settled (seed 7): seal_bank and the fluid rule must agree, so a generation change needs the settle test run first. Instead: Test the sink rule with tests/river_fluid.rs before pushing; keep the four-sided rule unless the fluid fixed point is changed too.
- **Village state blocks and the coarse fallback.** A roof stair is a state block: at the finest level it takes the cell over, but a coarse level reads only village.rs block(), so a cell with no block there vanishes at distance (the market awning did when it became stairs, only its counter stayed). Instead: Keep the plain block in block() under a state block that matters at a distance, and let the test that checks state cells sit in clear air skip stair cells. Checked: orvale_core tests, headless captures on seed 7.
- **A world-changing `=off` toggle must be in the gen cache key.** The app reuses cached columns
  (`gencache::generator_version`), so an A/B launch with a toggle not in `WORLD_TOGGLES` shows the cached world on
  both sides. Add new ground toggles there, or capture with `TERRANE_NO_GEN_CACHE=1` (13 Dec 2026).
- **A new biome missing from placement::BIOMES draws no plants.** MapleSpruce, Cherry and OldGrowth were not in placement::BIOMES, so 27-37% of their placed plants had no sprite; no test caught it (found by grasscensus, PR 1563) Instead: placement test every_land_biome_has_its_plants_drawn now fails to compile on a new Biome until it is sorted; still run grasscensus, a nonzero (no sprite) count means a biome or family is missing
- **Facing: turn every part of a site.** Study and weaver ignored their facing for floor, blocks and villager posts, so only the sites that had been turned by hand worked. Instead: Read a site through garden_layout buildings::cell_for and ground_for, villager posts through world_col/world_step, and run rotate::every_site_turns_all_four_ways after adding a house.
- **Check the water column, not the walkway beside it.** A tunnel river read as roofed because the dry walkway had a ceiling, while the water cells were open to the sky for 33 blocks. Instead: Test the cells the player complained about, and assert it in a unit test.

- **bench 7 never reaches a cliff.** Cliff shaping made chunks near cliffs about 2.3x slower, and bench 7 showed almost nothing: its view round the origin holds no cliff (they stay 700 blocks clear). Instead: Time chunk generation at a cliff site, with TERRANE_CLIFFS=off as the A side.
