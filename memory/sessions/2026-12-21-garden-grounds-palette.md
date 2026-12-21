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
