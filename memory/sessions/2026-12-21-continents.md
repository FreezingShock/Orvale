# 21 Dec 2026: continents

## Made
- `terrane_core/src/continent.rs` behind `TERRANE_CONTINENTS=on`; rock arches hollowed in `gen.rs`.
- #1481 (climate bands, one biome chain) merged in; it changes the default world and moves seed 7's plaza from
  (-95, 16) to (-96, -85). Two tests with pinned positions updated.

## Verified (and how)
- `cargo test --release -p terrane_core -p orvale_core` with the toggle off.
- Biome maps of seeds 7, 2026, 1 and headless (software Vulkan) views of seed 7 with the toggle on.
- Spawn flood fill: all landmarks and biomes on the starting continent, seeds 7, 2026, 1.
- `bench 7` on the 4-core cloud box, 3 runs each, off and on: generation 6.8-8.2 s and 7.1-8.5 s, inside the noise.

## Not verified
- Nothing on a GPU. LOD seams, coarse water and trails with the toggle on. Underpasses walked in game.
- The full test suite with the toggle on.

## Next
- Nathan walks it (PC), then tune and make it the default. Keep rivers out of most gorge floors.
- Capture preset `spawn_ring` still uses x = -95 from the old plaza.
