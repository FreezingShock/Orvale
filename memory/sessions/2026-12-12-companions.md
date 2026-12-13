# 2026-12-12 Companions reworked like Talismans

## Made
- `orvale_core::gameplay::companion`: table of 12, `CompanionPen` (sorted, capacity, one active, XP by key), level
  curve, `lines_at`, `feed`, `active_lines`. Items in `data::ITEMS` with recipes; `Layer::Companion` arms everywhere.
- `orvale_core::companion_forge`: 12 voxel critters on the talisman forge grid (`Build::has` added for face painting).
- Pouch moves generic: `Profile::pouch` plus `pouch_items/accepts/insert/take/restore`; `slots.rs` and the HUD use them.
- Stats `Source::Companion` (`companion_parts`), tooltip `tip::content_for` (level, perks, lore), save lines
  `companion*`, press XP feed in `app/character.rs`, hub badge/rows/fallback page, Companions page
  (`menu/book/companions.rs`), shared `talismans::capacity_pill` and `draw_piece`. Script check `expect side`.

## Verified (and how)
- cargo test: orvale_core 797, orvale_game 32, terrane_app 322, terrane_core boundaries ok. New tests: pen sort, toggle,
  feed and level-ups, perks, tooltip, save round trip.
- Headless capture `hud_book_pets` and model sheet checked by eye; `companions.input` all checks PASS (shift-click in,
  drag in, sort, click to pick, shift-click out). Screens in /mnt/project-files/companions/.

## Not verified
- Not seen on a real GPU or the Mac. Model readability at real icon size on the PC.
- XP feed uses each skill's base press XP (higher button tiers feed the same), like the level-up flash.

## Next
- Wire pen and Talismans bag upgrades to the Hearth Level milestones. Companion following the player (entities phase).
- Hearth Level page is still the generic grid.
