# Clean the plaza, real trees (9 Dec 2026)

## Made
- Removed the four banner posts (trunk and cloth on the plaza axes), the barrels (log stubs), and the well (Nate's pins on the fountain shot). The bench keeps its planks on stone legs. A new well, with a proper winch block, comes with the building rebuild.
- Lone trees are now grown by the world's tree generator (`terrane_core::tree::grow`, the spawn biome's species and leaf colours), cached per seed, instead of the hand-placed trunk and canopy. `lone_tree` is public so the coarse-LOD test can skip their ragged cells.

## Verified
- `cargo test -p orvale_core` passes.
- Headless captures (lavapipe, seed 7): /mnt/project-files/village-overhaul/v8/.

## Not verified
- Not benched (tree cells are built once per seed per thread, a hash lookup after). Not seen on GPU. Other seeds and biomes not looked at, only seed 7.

## Next
- Market stand, biome leaves on bushes and planter, path-to-marble transition, building rebuild with stairs.
