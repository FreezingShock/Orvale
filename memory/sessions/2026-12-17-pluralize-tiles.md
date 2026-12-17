# 2026-12-17: Pluralize Tile names

## Made
- The full Tile block now reads "Tiles" (`tile`). Its slab reads "Tiles Slab" and its stairs "Tiles Stair".
- Walls are unchanged: no tile wall exists yet. Ids are unchanged (`tile`, `tile_slab`, `tile_stair_*`).
- Deepslate, sandstone and red sandstone tiles already read plural from their ids and were not touched.

## Verified (and how)
- `cargo test --release -p orvale_core`: 1272 pass, incl. `kind_names_read_for_a_player` with new asserts for Tiles, Tiles Slab, Tiles Stair.
- `cargo test --release -p terrane_core`: pass (boundary guard included).
- Not built for Windows or Mac here; the change is name strings only, so CI is the check.

## Not verified
- Not seen in the running game. The Hearthbook and tooltip show the names but were not captured.

## Next
- Decide whether tile walls should exist (none today).
