# 6 Dec 2026: Spawn village biome picked by seed

## Made
- `terrain::spawn_biome(seed)` and the spawn zone in `terrain.rs` (zone, dithered feather, grass colour fade).
- `SpawnContent::surface_in(biome, ...)` hook in `content.rs`; `Spawn` in `orvale_core/src/village.rs` matches on the biome (Autumn and fallback both the plain plaza for now).
- Marsh clay (W3): scale 0.04 to 0.012 and only within 6 blocks of water.
- Salts `SPAWN_BIOME`, `SPAWN_ZONE` in `salt.rs`. Test `tests/spawn_biome.rs`.
- Earlier forced-autumn version was reverted before merge (never on main).

## Verified
- `cargo test --release -p terrane_core` and `-p orvale_core`: pass, including `boundaries` (new engine text names no game word).
- `cargo fmt --check` clean. Clippy warnings are the same as main (cullcount, gen.rs:58), none new.
- `digest` seeds 7, 2026, 1 changed as expected (spawn zone). Values: 49418eed7b3bdfc0, 0facae6865380c2d, 62569699d4b8a673.
- `bench 7` base vs new, two rounds on the 4-core box: level 2 equal; levels 3 and 4 within run-to-run noise.
- Headless captures (Xvfb, software GPU, NOT the PC): spawn views for seeds 7, 2026, 1. Seed 2026 base vs new compared. The horizontal stripes on the plaza are in the base too, so they are not from this change.

## Not verified
- Not run on the PC GPU. Visual check of the zone edge, grass colour and village theme is still to do.
- Marsh clay (W3) not looked at on a map; the digest is around spawn only, so it does not show W3.
- Bench noise: a 4-core box cannot judge a 2% change.

## Next
- Nate specifies blocks per biome; then add arms to `Spawn::surface_in`.
- W3 marsh check with `worldmap` on a marsh-heavy seed.
