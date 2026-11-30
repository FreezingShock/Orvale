# 2026-11-30: fix red main from the column cache (`column_sets_come_back_exactly`)

## Made
- `gencache.rs`: `BIOMES` now lists all 11 biomes (main added Highland, Marsh and Steppe in #82). The table had 8,
  so any cached column set holding the new biomes failed to decode and the test failed on main.
- Added `biome_table_lists_every_biome`, an exhaustive match over `Biome` in the test module. A new biome now stops the
  test from compiling until it is added to the match and to `BIOMES`, instead of failing later at runtime.
- Merged `origin/main` into the branch. The merge duplicated the `BLOCKS` and `BIOMES` tables in `gencache.rs`; the
  file was then taken from main and only the biome table changed.

## Verified
- Reproduced on a clean `origin/main`: `column_sets_come_back_exactly` panicked with "column set missing".
- `cargo test --release -p terrane_core`: all 26 unit tests and every integration test pass.
- `cargo build --release -p terrane_app -p orvale_launcher --locked`: builds.

## Not verified
- Not run on the PC or a Mac; nothing seen running.

## Next
- Table entries are still hand-kept. The test catches a missing biome but not a missing block with no matching colour.
