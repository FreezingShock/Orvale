# Terrain blocks: coarse dirt, forest floor, granite, andesite, slate (8 Dec 2026)

## Made
- Five terrain blocks and their ten slabs (bottom and top), appended after the crops in the block table:
  `coarse_dirt`, `forest_floor`, `granite`, `andesite`, `slate`. Ids 193 to 207 of the table (DEFS 178 to 192 before
  this change, so new ids are the last 15 of 193; see the table test for exact positions).
- Art lines in `orvale_core/src/block_art.rs`: coarse dirt (pebbles), forest floor (soil), granite and andesite
  (rock), slate (layers). Slabs take their base's art through the existing slab lookup.
- Gallery: the five blocks added at the end of `GALLERY`.
- Tests: the table-layout test now counts the terrain set and checks the new tail.

## Decisions taken in this session
- New blocks go at the end of the table, after the crops, so no existing id moves. Saves and the chunk cache store
  these numbers, so a reorder would corrupt them.
- Slabs for the terrain set are built in their own section (`TERRAIN_SLABS`), not added to `SLABS`, for the same reason.
- Granite uses the rock pattern, not a speckle, and slate uses horizontal layers on every face. The directional
  (vertical-on-sides) slate needs a new shader pattern: deferred.
- Nothing places these blocks in worldgen yet. Generation is unchanged.

## Not in this PR
- Diorite and calcite: Nate's picks read as colour variants on granite (diorite speckle, calcite veins, randomised).
  Not implemented. Waiting on Nate to say whether they are blocks or granite variants.
- Directional slate (vertical layers on the sides).
- Worldgen placement of any new terrain block.
- Creative menu and recipes for the new slabs.

## Verified (and how)
- `tools/quiet.sh fmt cargo fmt --all`: ok.
- `cargo test --release -p orvale_core`: 633 tests passed, 0 failed (the block-table and gallery tests included).
- `cargo test --release -p terrane_core`: 366 tests passed in the log, 0 failed.
- World digests (`cargo run --release -p orvale_core --bin digest`, seeds 7, 2026, 1) are identical before and after
  the change: generation is unchanged.

## Not verified
- The game build (`orvale_game`, CI's app-windows and app-macos) was not built here.
- The new blocks' look in the game was not captured or seen. The mockups came from `/mnt/project-files/block-proposals/`,
  code-drawn in Python, so the in-engine look may differ. A headless gallery capture is still to do.
- GPU check: pending, after merge on Nate's PC.

## Next
- Nate: say whether diorite and calcite become blocks or granite variants, and approve directional slate.
- Add the gallery capture (`TERRANE_BLOCK_GALLERY=1` preset) and check the five new cubes.
- Decide where the terrain blocks generate (biome and cliff rules), then bench and digest the change.
