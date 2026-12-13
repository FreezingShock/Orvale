# Hearthbook pages rework, part 1 (12 Dec 2026)

## Made
- Map tile replaces Waystones (opens the fullscreen map, `BookAct::Map`); Heirlooms removed everywhere (tile, page,
  `heirloom_seeds`, Profile chip, festival text, glyph mapping; the E044 glyph stays in the font).
- Quests: `orvale_core::hub::quests` (14 quests, goals from Collections counts and skill levels, chains, festival seasons,
  Hearth XP source) and `menu/book/quests.rs` (board plus card).
- Calendar overhaul: `menu/book/calendar.rs` rewritten (ribbon, grid, day card, strip); `calendar::grid_for`, `moon`.
- Reward pages: `orvale_core::hub::rewards` and `menu/book/rewards.rs`; milestone slots (`Slot::opens_milestone`) and
  level slots open them. `page_named` takes `reward_<material>_<n>` and `reward_level_<skill>_<n>`.
- Main row of two centres between columns. Script check `expect map open|closed`. Script
  `docs/workflow/input-scripts/hearthbook_pages.input`.

## Verified (and how)
- `cargo test --release`: orvale_core 786 pass, orvale_game 32 pass (new: reward clicks and Back, reward preset names, Map
  tile returns `BookAct::Map`), terrane_core 299 pass (boundary guard included), terrane_app 322 pass. Clippy count on the
  three crates unchanged from main (103). `cargo fmt --check` clean on touched crates.
- Headless captures (lavapipe, Xvfb, 1280x720): presets `hud_book`, `hud_book_quests`, `hud_book_calendar`,
  `hud_book_reward_cobble_2`, `hud_book_reward_level_farming_5`, and the script's 10 shots; 7 of 7 checks pass.
  Shots in /mnt/project-files/hearthbook-pages/.

## Not verified
- Not seen on a real GPU or on the Mac. The first script run lost two clicks on lavapipe (known pitfall); the rerun and the
  egui click test both pass.
- Quest names, givers, amounts and rewards are placeholders for Nate to tune.

## Next
- Companions reworked like Talismans (own item type, a slotless pen, one companion at your side gives its stats).
- Hearth Level page is still the generic grid; a rework would fit the same pattern.
