# Pitfalls: worldgen, biomes, landmarks, trees, plants

Read when you touch generation (`terrain.rs`, `gen.rs`, `plan.rs`, `tree.rs`, `foliage.rs`, `gencache.rs`), a biome,
a landmark or the spawn plaza's ground. The always-read rules are in `PITFALLS.md`. How the code works: `docs/kb/engine/worldgen.md`.

## Generation rules

- **A speed change must keep the world; check it with a digest.** Generation or meshing changes go through the digest in
  `PITFALLS.md` (Code). Plants and props come from the seed and the column, never from neighbours.
- **Plants and props come from the seed and the column, never from neighbours.** `placement.rs` decides each plant
  from its seed and column only, and the tests check the result does not change with load order. A plant pass
  that reads the next chunk breaks that. The edge cleanup for clumped grass was left out for this reason.
- **Changing generation code also clears the chunk cache.** `gencache::SOURCES` hashes the files that decide the blocks of
  a chunk, so a new module that `gen.rs` reaches must be added there. `tests/gencache.rs` fails if one is missing. Colour
  edits in `block.rs` also clear it (colours share the file); a cold load then costs about 2.5x a warm one for that run.
- **A per-thread cache of noise corners is not faster (4 Dec 2026).** A direct-mapped cache of the four lattice values per
  cell hit 95% of the time on a column set and was still no faster: the thread-local lookup costs about what the four hashes
  do. Each `value` call is bound by 64-bit multiplies, not by memory. For a real gain, compute the corners once per column
  set and pass them down, rather than looking them up per call (`memory/sessions/archive/2026-12-04-speed-terrain-noise.md`).

## Spawn ground and landmarks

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

## Trees

- **Trunks showed through canopies at levels 1 and 2.** Trees wrote wood first and kept the first block in each coarse
  cell, so a trunk held its cell and the leaves beside it were lost. Leaves now take a coarse cell over wood
  (`plant_trees`, the `over` layer). After a tree change, check `treesheet` at level 1 for dark trunk spots in the canopy.
- **Full trees at far levels cost about 6x the generation time.** Each far chunk planted every tree at full size. Far
  levels now draw one leaf stack per forest column (`far_carpet`). Measure with `bench` before adding any per-tree work
  that runs in every chunk.
- **Tree candidates must stay within `MAX_REACH` of the chunk.** A canopy wider than the planting margin is cut at the
  chunk edge. Keep species within `tree::MAX_REACH` and check with the species test.

## Biomes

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

- **Check formatting before push.** PR 720 went red on lint for rustfmt line breaks in gen.rs and terrain.rs, one push after it was ready. Instead: Run cargo fmt --all -- --check before every push. A lint failure costs a full CI cycle.

- **Callgrind can crash on the cloud box.** valgrind callgrind on the bench binary died with a brk segment overflow, so no instruction count. Timing is noisy (25 to 27 s on one box). Instead: Use wall-clock runs (3 each, alternating before and after) and say so, or fall back to a smaller view if callgrind is needed.

- **Lazy noise saves nothing when the branch always runs.** Moving two palette fbm calls into their branches left Ir unchanged (318.36G vs 318.37G). Instead: Check the branch rate with a count before making a noise call lazy.

- **Village state blocks and the coarse fallback.** A roof stair is a state block: at the finest level it takes the cell over, but a coarse level reads only village.rs block(), so a cell with no block there vanishes at distance (the market awning did when it became stairs, only its counter stayed). Instead: Keep the plain block in block() under a state block that matters at a distance, and let the test that checks state cells sit in clear air skip stair cells. Checked: orvale_core tests, headless captures on seed 7.

- **A derived cost figure needs its own count.** The 11 Dec audit said shape ran about 7 times per column by dividing all shape calls by columns built; the real cause was a 7-block shore ring (about 2,116 samples per 1,024-column set). Instead: Count the thing you claim (calls per set from callgrind's caller list), not a ratio of two totals.

- **bench 7 understates cache wins.** bench builds a fresh World for each build order, so a cache shared between column sets (TERRANE_RING_FROM_CACHE) gets few hits there; Ir fell only 3.3%. Instead: Judge a cross-chunk cache on parbench and the PC load log as well as callgrind bench.

## Moved from the core file (13 Dec 2026)

- **Generation must not depend on load order.** Never read a neighbouring chunk while generating; derive everything from
  the seed and world position.
- **A speed change that must not change the world needs a digest.** Compare digests for seeds 7, 2026 and 1 before and
  after (`docs/kb/engine/determinism-and-gencache.md`). Without them it is not known to be bit-identical.
- **A world-changing `=off` toggle must be in the gen cache key.** The app reuses cached columns
  (`gencache::generator_version`), so an A/B launch with a toggle not in `WORLD_TOGGLES` shows the cached world on
  both sides. Add new ground toggles there, or capture with `TERRANE_NO_GEN_CACHE=1` (13 Dec 2026).

- **A new biome missing from placement::BIOMES draws no plants.** MapleSpruce, Cherry and OldGrowth were not in placement::BIOMES, so 27-37% of their placed plants had no sprite; no test caught it (found by grasscensus, PR 1563) Instead: placement test every_land_biome_has_its_plants_drawn now fails to compile on a new Biome until it is sorted; still run grasscensus, a nonzero (no sprite) count means a biome or family is missing

- **Aiming tools/snap.sh in the Garden blind.** Guessing eye heights for DIM=garden views put cameras inside cherry trees or foliage, and a small prop could not be judged. Instead: Print ground_top(x, z) for the target from a throwaway test first, stand 6 to 8 blocks off on open paving, and avoid the plaza planters (cherry crowns).

- **Facing: turn every part of a site.** Study and weaver ignored their facing for floor, blocks and villager posts, so only the sites that had been turned by hand worked. Instead: Read a site through garden_layout buildings::cell_for and ground_for, villager posts through world_col/world_step, and run rotate::every_site_turns_all_four_ways after adding a house.
