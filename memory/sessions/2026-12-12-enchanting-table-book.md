# 2026-12-12: enchanting table model and floating book

Thread "Animate the enchanting table book" (coordinator relay, Nate's references of the Minecraft table as a target for feel).

## Made
- The enchanting table is a fine-voxel model block (`models::TABLE_MODEL`, art `enchant_table::table`): dark blue-purple stone
  foot and column, red cloth top with gold hem and sigil, a cyan diamond on each corner. Same id as before; placing needs only an
  open cell and not the player's body.
- The book: `enchant_table::rig` (spine, two leaves, one turning page, on the shared creature joints) and `Book` (pure state).
  Floats, bobs, turns to face you, closed it shows its cover and as you come inside 4.5 blocks it turns square and parts its
  covers (0.9 s, eased), a page turns every 4 s while open, and it closes again past 6 blocks.
- `App::tables_draw` draws the books of tables near the camera (registry fed from `placed_more`), with half-detail LOD and
  a soft shadow on the cloth. `TERRANE_TABLE_BOOK=off`, `TERRANE_TABLE_STEP`.
- `TERRANE_TABLE_LAB` (and `=stress`), preset `table_lab`, scripts `enchant_table_walk`, `enchant_table_open`, `enchant_table_bench`.

## Verified (and how)
- Unit tests: orvale_core 945, terrane_core 325 (boundary guard), terrane_app 346; 8 new tests (open/close hysteresis, easing has
  no jump, short-way turn, continuous pose, page turn, registry, model fits).
- Headless lavapipe: `table_lab` captures, filmstrips from `enchant_table_open.input` (closed, turn, part, flutter, close),
  `station_blocks.input` and `station_blocks_art.input` all PASS with the table as a model (aim, right-click menu).
- Bench (stress lab, 106 tables, software GPU, main-thread character span): 0.08 ms books off, 8.5 ms full detail, 4.3 ms with the
  half-detail step. Pictures in `/mnt/project-files/enchanting-table-book/`.

## Not verified
- Real GPU and Mac: nothing here was seen off lavapipe. The cost numbers are software-GPU frames; only the CPU span is a fair read.
- The page that turns draws grey on its shaded side (cream under blue-purple shade); a tint tweak may be wanted.
- The walk script moves by real keys and is timing-dependent on a slow machine; the filmstrip script is the dependable one.
- No sound, no glyph particles flying from table to book yet.

## Next
- GPU check on the PC (preset `table_lab`, both scripts) and a Mac look.
- Optional: glyph motes from the table to the book (`terrane_core::particles`), a hum sound on open (`Event`), enchant burst on the book when an enchant lands.
