# 2026-12-13 Enchanting table: bind to a book

## Made
- Table column has a Piece / Book switch. Book mode lists every enchant the Enchanting skill opens (no gear needed) and the button reads "Bind book".
- Core: `station::book_offers`, `book_cost` (uses `book::bind_cost`, so the pages cost follows #1297's PAGES change without edits here) and `bind_book` (wisdom, skill XP, XP levels, surge). Hud field `station_book`, reset on open.
- Core test for binding.

## Verified (and how)
- `cargo test -p orvale_core station`: 12 passed. `cargo check -p orvale_game` clean (fake alsa.pc, since the container lacks alsa).

## Not verified
- Not seen running; no capture or input script run. Layout of the new chips and shorter list unchecked on a GPU.

## Next
- Add Book-mode shots to station_blocks.input on the PC.
