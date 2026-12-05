# Content ids, stage S3: the gencache follows the block table

## Made
- `crates/orvale/src/ids.rs`: `table_source()`, the block names in id order, one per line. Two tests: the text lists
  every block in order, and a gencache folder follows the table (same table, same folder; a changed name, new folder).
- `crates/terrane_app/src/worker.rs`: the cache is opened with the spawn source, a NUL, then `table_source()`.
  This is the only change in the app, one call site.
- No change to `terrane_core`: `GenCache::open` already hashes whatever source string it is given.

## Verified (how)
- Linux, 4 cores (not the PC): `cargo test --release -p orvale` passes, including the two new tests.
  `cargo check --release -p terrane_app --no-default-features` passes. `cargo fmt --all -- --check` clean.
- Digests unchanged, `cargo run --release -p orvale --bin digest`: seed 7 `35402dc914b209fc`, seed 2026
  `344c664462579be9`, seed 1 `b8f13eca0153ca6a`. The table does not change the world, only the cache folder name.

## Not verified
- The game binary (`orvale_game`) was not built here (needs ALSA, not installed). CI builds it on Windows and macOS.
- Not seen running. Effect for players: the first launch after this merges starts with an empty gen cache (a new
  folder, and the open deletes the old one), so the first world load is cold. Expect one slower load, then normal.
- Bench of warm vs cold load not run: this change alters no generation or meshing code.

## Next
- S4: region edits as `TRN3` with a per-file name palette. `TRN2` files are read through `LEGACY_BLOCKS_V1`.
  This touches `terrane_core/src/region.rs`, `edit.rs`, the region call sites and the worlds in `saves/`.
