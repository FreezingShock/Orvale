# Enchanted books and the enchant burst (12 Dec 2026)

## Made
- `gameplay/book.rs`: book item (`Layer::Book`), bind at the table (`bind`, `can_bind`, `bind_cost`), apply at the anvil
  (`preview`, `apply`, book+book merge), tooltip lines. `enchant::book_preview`/`apply_book` (the merge with the fit rule),
  `CombineError::DoesNotFit`. 16 tests.
- `book_forge.rs`: the book model (cover by enchant kind, glowing gem and runes). Icon cache key includes the glint.
- `enchant_fx.rs`: the burst on `terrane_core::particles` (ring, star, column; surge ring and flash), `Hud::enchant_bursts`
  drained in `app/frame.rs`. 2 tests.
- Rarity of a book = best enchant; no stats while carried; save round trip test; captures `hud_icons_books`,
  `hud_tip_enchant_book`, `enchant_burst_<kind>_<pct>`. Docs: ENCHANTING.md; decision 2026-12-12-enchanted-books.

## Verified (and how)
- `cargo test -p orvale_core` (all pass), `terrane_core` tests (boundary guard), `cargo check --workspace --all-targets`.
- Headless lavapipe captures of all six presets, looked at (/mnt/project-files/enchant-books/).

## Not verified
- On a real GPU or on the Mac. The burst has not been seen in a running game (only frozen in captures).
- The table's "bind to a book" and the anvil's "apply book" screens are NOT built: the station thread owns
  `menu/station.rs` and is wiring the table (branch claude/project-thread-id1046). The sound `EnchantApply` is never
  played yet for the same reason.

## Next
- After the station PR merges: table gets a "Bind to book" toggle (any enchant, no gear), anvil gets a book slot and
  Apply button; both push `Event::EnchantApply` and `hud.enchant_bursts`. Then a scripted-input check.
- Real Blank Book recipe? (Wool is the placeholder page cost.) Books as village or chest loot.
