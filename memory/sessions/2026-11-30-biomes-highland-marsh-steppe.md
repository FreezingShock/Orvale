# Biomes: highland, marsh, steppe; shared salts fixed

## Made
- Three biomes in `terrain.rs`: Highland (above 70, scree and heath), Marsh (under 12 above sea, wet and gently
  sloped, clay and willows), Steppe (warm and dry, olive grass with wheat, sparse acacias). Each uses existing blocks.
- Tree species, leaf colours, foliage and grass-colour ramps for the three (`tree.rs`, `foliage.rs`, `terrain.rs`).
- Shared salts split: `TREE_KEEP` 0x57 (was shared with `LANDMARK_TREE_ROLL`), `FOLIAGE_PATCH` 0xF17 (was 0xF10).
- `worldmap` prints the 11 biome shares.
- Test updates: plant biome list in `tests/foliage.rs` includes the three new biomes.

## Verified
- `cargo test --release -p terrane_core`: all pass (including `grass_color_changes_gently_across_biome_borders`,
  which caught a 64-level jump at first and then a 13-level jump; both fixed by wider ramps).
- `worldmap 7`: Highland 10%, Marsh 7%, Steppe 7%. Seed 2026: Highland 5%, Marsh 7%, Steppe 4%.
- Side-by-side map vs main for seed 7 (PNG in the scratchpad, not committed).
- `bench 7` on current main: 297983 quads, 15676026 chunk bytes. This branch: 311203 quads, 15541140 bytes.
  Generation time unchanged (2.49 s on main, 2.52 s here).
- Clippy: 4 warnings, same as before this PR.

## Not verified
- No captures: the headless capture mode was not run, so the new biomes have not been seen in the game.
- Marsh looks speckled on the map. Not yet fixed.

## Next
- Captures for the three biomes once the capture preset is added.
- PR 3: ridges, valleys, ocean shelves.
