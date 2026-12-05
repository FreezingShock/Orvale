# Coastal palms on the shore sand

## Made
- `block.rs`: new `Palm` block (#2f8f3a, the style lab's palm green), appended. `is_leaf` includes it, so fronds draw as cutout leaves.
- `tree.rs`: `Species::Palm`, in `SPECIES`. Shape follows the style lab's palm: a trunk of 5 to 7 blocks that leans one way and steps sideways at heights 3 and 5; eight fronds from the top (straight ones reach 3, diagonals 2, all drooping). `choose` gives palms on `Biome::Beach`.
- `terrain.rs`: beach density 0.05 + 0.25 x grove, but only where the top is sand.
- `gen.rs`: palms need dry sand under the base. A palm block whose cell (at its level of detail) reaches the water is dropped, so no palm touches the sea. The far carpet applies the same rule to beach columns.
- `bin/treesheet.rs`: the palm replaces the autumn birch tile.

## Verified
- `cargo test --release -p terrane_core`: all pass, including `coarse_cells_are_water_wherever_fine_water_is`, which failed before the dry-cell rule.
- `cargo build --release -p terrane_app` builds.
- Palm blocks in a 16x16-chunk area at lod 0: 42 (seed 7), 106 (seed 42), 0 (seed 2026, that area has no sand shore).
- Headless capture, seed 7: palms along the shore, and a close-up of one palm.

## Not verified
- Not compared with the style lab shots side by side (the lab screenshots are not in the repo; the palm shape comes from the lab's build code).
- Shore sand is narrow here, so palms stand at the edge. Wider beaches would need a different shore rule.
- The palm count on seed 2026 is zero in that area; more seeds are not checked.

## Next
1. Nathan looks at the shore palms in the game (`scripts/update_and_run.bat`).
