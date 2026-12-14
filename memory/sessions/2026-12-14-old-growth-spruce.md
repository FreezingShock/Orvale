# Old Growth Spruce biome (14 Dec 2026)

## Made
- New `Biome::OldGrowth` ("Old Growth Spruce Forest"): patches carved out of the pine forest by a slow noise field (`terrain.rs old_growth_field`, salt `OLD_GROWTH`, threshold 0.56), about 2-3% of land on seeds 7, 2026 and 1 (`biomemap`).
- Trees: 3 in 4 are `GiantSpruce` (2x2 trunk), rest spruce; old-growth giants are 27-31 tall (others 22-29). Stand density 0.52-0.66 with no glades, so the trunks have room.
- Ground: cool dark moss green `OLD_GROWTH_GRASS` [54,104,76] on pine grass, soft-blended at the edges; the forest-floor cover applies. Placement rules: ferns, moss, fallen logs, stumps, mossy boulders, both mushrooms, little grass.
- Wired through every biome match: gencache (table, index 13), names, map colour, fishing pool, hearth finds (13 -> 14), sky haze, village wood group, ambient sound, `biomemap`/`worldmap` bins.
- Mushrooms checked: red and brown already exist as fine-voxel 3D sprites.

## Verified (and how)
- `cargo test --release -p terrane_core -p orvale_core` pass, plus a species-mix test.
- `bench` seed 7 before/after: level 0-4 ms per chunk within noise (about +-10%). The view at spawn holds no old growth, so this does not time the new biome's own trees.
- Headless captures built and ran, but I never framed an old-growth patch (camera aiming was unreliable), so the look is NOT seen.

## Not verified
- How it looks, other seasons, real GPU, Mac, load with old growth in view, tree LOD at 31 blocks tall.

## Next
- A capture preset aimed at an old-growth patch (seed 7 around -176, 360), then look pass and tuning of density and ground colour.
