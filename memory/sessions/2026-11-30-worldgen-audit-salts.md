# Worldgen audit, named salts, dead code

## Made
- `docs/engine/WORLDGEN.md`: pipeline, seed scheme, dead code, baseline bench, weak spots, PR plan.
- `crates/terrane_core/src/salt.rs`: every sub-seed salt in one named list. Call sites use `salt::NAME`.
  `salt.rs` is listed in `gencache::SOURCES`.
- Removed `terrain::BIOME_COUNT` and `Chunk::is_uniform` (unused).

## Verified
- Output identical: `worldmap` PPM byte-equal to the pre-change build for seeds 7, 2026, 1, 2; `bench 7` quad and
  byte counts equal (825785 quads, 15609250 chunk bytes).
- `cargo test --release -p terrane_core`: all suites pass. `cargo fmt --all` clean. Clippy: 2 warnings, both older.
- Baseline: `bench 7` generate 2.50 s for 2744 chunks; level 4 costs 7.4 ms per chunk.

## Not verified
- terrane_app was not built in this session (no change to its API; the removed items had no users there).
- No captures: nothing visual changed.

## Found, not fixed (on purpose: fixing changes the world)
- `LANDMARK_TREE_ROLL` (0x56) is shared by a landmark roll and a tree keep roll.
- `VILLAGE_ROCK` and `FOLIAGE_PATCH` are both 0xF10.

## Next
- PR 2: new biomes. Then terrain (ridges, ocean shelves), landmark placement, seed fix, speed.
