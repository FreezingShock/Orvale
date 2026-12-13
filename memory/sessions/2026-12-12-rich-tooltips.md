# Rich tooltips for pets, enchants, reforges, talismans, books, beds, wool, stations and sets (12 Dec 2026)

## Made
- `gameplay/tip_blocks.rs` (data and builders, 4 tests), `Content.top/blocks/set_blocks/stat_max`, `book::fits`,
  `enchant::Chip` kind/level/peak/effect.
- `orvale_game/src/hud_tip_blocks.rs` painter; `hud_tip_enchants.rs` grouped Shift view + SHIFT caption; ability cost cells;
  centred rich text (`hud_tip_rich::rich_aligned`); tall tooltips clamp to the screen top; lore centred.
- Set tooltip: 1PC (piece's own stat) / 2PC / 4PC tiers lit by pieces worn; "Piece:" line removed.
- Capture presets `hud_tip_rich_<pet|reforge|talisman|bed|wool|crafting|anvil|table|set1..set4>` (`hud::rich_demo`); the existing
  `hud_tip_enchant` (+ `TERRANE_TIP_EXPAND=1`), `hud_tip_ability`, `hud_tip_enchant_book` cover the rest.

## Verified (and how)
- `cargo test --release -p orvale_core` (936 pass) and `-p terrane_core` (322 pass, boundary guard), `cargo fmt`, clippy clean on new files.
- Headless lavapipe captures at 1920x1080 of every tooltip kind, looked at: /mnt/project-files/tooltip-rich/.

## Not verified
- Real GPU and Mac. Tooltip cost per frame (layouts are rebuilt each frame while a tip is open, like the old rows; no bench).
- Stat words in the Hearthbook companion tiles and the Recipe Book still use their own tips (not touched).
- Effect and perk texts are existing data; no new balance numbers.

## Next
- Nate's look at the captures. Possible follow-ups: Faster-on line and the Hearthbook pet card in the same style.
