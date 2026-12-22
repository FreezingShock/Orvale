# Worldgen, biomes, landmarks and trees

Read when you touch generation, a biome, a landmark or the spawn ground. Rules for every change are in `CLAUDE.md`.

## How to work here

- Read `docs/world/TERRAIN.md` and `PLACEMENT.md` for terrain or placement work.
- Run `cargo test --release -p terrane_core` and check far levels as well as level 0.

## Pitfalls

- **Digests only cover the spawn area.** A speed change needs seeds 7, 2026, 1 compared before and after. A block-id change also needs a test that counts new ids over a wider area.
- **A world-changing toggle must be in the gen cache key.** Otherwise an A/B launch shows the cached world twice (`WORLD_TOGGLES`, or `TERRANE_NO_GEN_CACHE=1`). Edits to `block.rs` colours also clear the cache.
- **The spawn ground is forced to at least SEA + 6.** Coastal seeds get a cliff edge. Scan seeds 1 to 40 for the step before changing a blend. Flat area and paving use one circle (`Kind::blend_flat`, `village_top`); a square cut into the ramp reads as a pit.
- **Coarse levels miss thin or odd-height things.** Take the topmost landmark block in the cell (`gen::landmark_cell`), pave through `village::surface`, keep canopies out of landmark props, and keep a plain block under a state block seen at distance (roof stairs vanished).
- **Far trees are cheap on purpose.** Full trees far away cost 6x. Use `far_carpet`, let leaves take a coarse cell over wood (check `treesheet` level 1), and stay inside `tree::MAX_REACH`. Bench any per-tree work that runs in every chunk.
- **A new biome goes in four places.** `terrain.rs`, `tree.rs`, `foliage.rs`, `gencache.rs`, plus `placement::BIOMES`; run core tests on current main and `grasscensus` (no-sprite count must be 0).
- **A high-ground rule must not override moisture.** "Above 70" turned forests to bare stone. Check a rule's share with `worldmap`.
- **Relief and noise break other tests.** Raw-height relief broke trail grades (use landform extra); crags moved LOD seam limits (record the new numbers, check on GPU); colour noise above 0.025 frequency broke the grass gradient test.
- **A sink rule must agree with the fluid rule.** Run `tests/river_fluid.rs` before pushing a change to sinking beside water.
- **Turn every part of a site.** Floor, blocks and villager posts go through `cell_for`, `ground_for`, `world_col`; run `every_site_turns_all_four_ways`.
- **Check the water column, not the walkway beside it.** A tunnel river was open to the sky while the walkway had a ceiling. Test the cells the player complained about.
- **bench 7 never reaches a cliff.** Time generation at a cliff site, with `TERRANE_CLIFFS=off` as the A side.
- **Block-by-block 3D shapes float.** Each cliff block passed its own rule, leaving thousands of blocks in mid-air; renders hid most of them. Instead: Flood from the ground with a path limit under the chunk margin, and test that nothing is loose.
- **A fixed map asks the same column many times.** Garden chunks took 19 ms each (normal ground about 1): every cell asked every overlay, and each worked out its column again. In the PC log it looked like a serial step. Instead: Time one chunk first (examples/gardenbench.rs: ms a chunk and a digest). Memo per-column answers (garden_layout/memo.rs); gate overlays by column (reaches).
- **Count what a removal pass removes.** The loose-rock pass passed its zero-loose test and deleted mountainsides over wide hollows; 9 renders did not show it. Instead: Compare solid counts before and after (or lod0 against lod1) for any pass that deletes blocks.
- **Check the base picture is from the build you think.** Before pictures taken on a branch with an unmerged bug showed rubble and nearly passed as the cliff style. Instead: Shoot the before side from origin/main's generator.
