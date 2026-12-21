# Garden grounds palette (21 Dec 2026)

## Made
- New `garden_layout/palette.rs`: one place for the Garden's ground blocks. Plaza in bands (gravel brick, stone brick, mossy stone, cobble) with grass and flower patches on the rim and four wall-ringed planters flanking the arrival circle. Avenue paving mixes stone brick, mossy brick, cobble and gravel brick, with a gravel/coarse-dirt/path shoulder. Paths mix path, coarse dirt and gravel in drifts. Verges, wild coast, orchard, meadow and cherry verges get flowers in colour drifts, ferns, bracken, mushrooms. Farm edges use low mossy/cobble/stone-brick walls instead of full cobble cubes. Stubble and wild plots mix dirt and coarse dirt (both tillable).
- `is_path_surface` replaces the `== "path"` checks in the trailhead scan and the path-network test. `is_wild_prop` lists the new plants and walls so they regrow.
- DETAIL.md rule 17.

## Verified
- `cargo test --release -p orvale_core garden`: 93 passed, 3 ignored. Headless `tools/snap.sh` captures (DIM=garden) of the plaza, avenue and a field, before and after, in `/mnt/project-files/garden-map-polish/`.

## Not verified
- Real GPU look; two coast/avenue camera angles landed inside terrain, so the coast and trailheads were not seen after the change. No bench of generation cost (the palette adds a few noise calls per column).
- Buildings and their yards (other thread) still use plain `path`.

## Next
- Look at the coast and foothills from the ground on a GPU; plaza benches and signposts; bridge and dock decks; stepping stones on verges.

## Round 2 (21 Dec, Nate's plaza comment and audit ask)
- Plaza rebuilt around the arrival: medallion of gravel brick, stone and a cobble border centred on the spawn/portal axis, a 3-wide stone walk north, four lanterns instead of a ring, and four 5x5 walled planters each holding a different cherry tree (weeping, round, tall, twin-limbed) from `garden_layout/plaza_trees.rs` (hooked in `overlay`, not `detail_cell`, so the prop test is unaffected). The spawn itself did not move: it must stay on the south rim (arrival tests, island edge).
- Audit: flat green stretches in orchard and cherry plots now get flower/fern drifts (`palette::drift`); the other findings (coast, trailheads) were not re-seen.
- Trees: Study, Weaver, Cookhouse and GrowerHome get the Fletcher's 9-block clear yard (buildings thread's ask); the island tree-count floor in `trees_grow_everywhere_they_should` is now 400 (was 430).
- Verified: garden tests 93 passed; captures in `/mnt/project-files/garden-map-polish/r4/`. Not seen on GPU.
