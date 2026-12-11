# 6 Dec 2026: Hearthbook in the Pack

## Made
- `terrane_app/src/hud/pack.rs`: two wells, `faces` (pure), tabs, `gear_face`, the vertical swap, taller sheet.
- `game.rs` seam: `Game::book`, `book_back`, `book_reset`, `open_options`, `BookFrame`, `BookAct`. `Hud::book_open`,
  `book_t`, `book_act`. M is `toggle_book`, E is `toggle_pack`, Esc steps back inside the book.
- `orvale_game/src/menu/book.rs` replaces `hub.rs` and `hub_storage.rs`: the book at the Pack's 50 pt slot.
- Capture presets `hud_book`, `hud_book_<page>`, `hud_book_track_<skill>`, `hud_book_swap_<percent>`.
- Tests: book (every slot, every page, back, no clicks while swapping, layout fits) and pack (wells fill the room).

## Verified (and how)
- `cargo test --release -p orvale_game -p terrane_app -p terrane_ui -p terrane_core --test boundaries` pass.
- Headless captures on lavapipe under Xvfb at 1280x800: gear, book main, Skills, Mining track, Collections tooltip, and the
  swap at 15, 35, 60 and 85 percent. I looked at them.

## Not verified
- Real GPU look and feel (PC or Mac), and the swap's motion in real time (captures hold single frames).
- Window sizes under 800 pt tall (the sheet grows less there; the book fits 256 pt by test but was not looked at).
- Mac build (CI checks it).

## Next
- PC look at the swap and the page rises; tune `BOOK_OPEN_SECS`, `GEAR_SINK` and the tab bar by eye.
- Decide whether the main rows should spread to the full width.
- Quests, Companions and the other locked pages still show designed content only.
