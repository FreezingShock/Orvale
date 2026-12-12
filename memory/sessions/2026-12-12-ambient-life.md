# 12 Dec 2026: ambient life

## Made
- `orvale_core/src/ambient_life.rs`: five kinds of small living things drawn as particle cubes and streaks (the one particle system, `terrane_core::particles`), rebuilt each frame into its own pool, so it never pushes out combat or water particles.
  - Fireflies at dusk and night (fade in 18:20 to 19:50, out 04:35 to 05:55): meadow, marsh, forest, a few in steppe, pine and autumn woods. None in winter, few in autumn, none in rain or underwater.
  - Falling leaves under trees: spawn at crown height where the tree share is high, sway and tumble down, lie 2.5 s. Orange, red, gold in autumn and in the Autumn biome; the biome's grass colour in spring and summer; muted brown in winter; dark green needles in pine woods. Most in autumn.
  - Sun motes by day: more under foliage, more with a low sun (morning, evening), fewer in rain.
  - Butterflies by day in spring and summer (meadow first). Birds by day (all seasons, fewer in winter): sit, hop and peck, and fly off flapping when the player walks near (3.2 blocks) or runs (9 blocks).
- Glue in `terrane_app/src/app/character.rs` (`ambient_life`), drawn beside the water particles. Toggles: `TERRANE_AMBIENT=off|0..1`, `TERRANE_AMBIENT_RANGE`, `TERRANE_AMBIENT_LOG`.
- Drift comes from the real wind (`Wind::pack`, #1113): direction and strength. Fireflies have a soft glow: `Frame::halo`, a camera-facing round fade (the shadow blob's shader kind) in the firefly's colour, with a small lit core.
- Caps: 34 fireflies, 34 leaves, 38 motes, 8 butterflies, 5 birds. About 70 cubes in a busy dusk meadow, never above about 330.
- 6 unit tests (season, biome, rain, scatter, determinism, caps).

## Verified (and how)
- `cargo test --release -p orvale_core --lib ambient_life`: 6 pass. `cargo test -p terrane_core --test boundaries`: pass. `cargo build --release -p orvale_game --locked`: builds on Linux.
- Bench (`ambient_bench`, 4-core cloud box, measured): 5 us per update with 40 critters and 69 cubes. Ground lookups: one per spawn plus one per critter every half second (about 100 a second at a full population); not timed against the real terrain.
- Headless captures (lavapipe, seeds 7, 2026, 1) in /mnt/project-files/ambient-life/: flying birds with flapping wings, butterflies, fireflies at 21:30, a falling leaf in the autumn wood. Captures use `TERRANE_AMBIENT_RANGE=0.45` to bring the creatures close.

## Not verified
- Not seen on a real GPU or running live. The glow is a soft alpha disc (not additive), so it looks right on dark ground but is faint on bright ground. Judge on the PC.
- Rain: `Scene::rain` is false everywhere until the weather work lands; wire it then.
- Sun motes are placed by foliage nearby and the sun's height, not from the real shadow map, so they float near trees rather than in measured light shafts.
- Leaves spawn from a tree-density guess at crown height, not from real leaf blocks, so a few can start in open air above a tree. Critters land on the terrain height, so they ignore buildings.
- Frame cost on the PC (fps before and after) not measured.

## Next
- PC run: fps with `TERRANE_AMBIENT=off` against on at dusk in a meadow, and a look at the five effects.
- Real wind and rain when the weather and plants threads land.
- A settings slider (Effects) for the density; today it is env only.
