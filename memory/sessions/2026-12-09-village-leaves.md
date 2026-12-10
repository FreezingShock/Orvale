# Biome leaves for the village foliage (9 Dec 2026)

## Made
- Planter cushions, field hedges, apple-tree canopies' sibling foliage and bushes now take the spawn biome's broadleaf leaf blocks (`leaves(seed)`, the same `Species::leaves` the world's trees use), replacing hardcoded autumn, gold and light leaves. Nate: "the leaves should match the biome its in".

## Verified
- `cargo test -p orvale_core` passes. Headless captures (seed 7 Autumn, seed 3): /mnt/project-files/village-overhaul/v9/.

## Not verified
- Not benched (one lookup per leaf cell). Not seen on GPU. Orchard apple canopies were left as authored.

## Next
- Market stand, path-to-marble transition, building rebuild.
