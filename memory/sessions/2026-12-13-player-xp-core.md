# Player XP core and the Enchant button

## Made
- `gameplay/xp.rs`: `PlayerXp` (level, progress, fill, gain, spend_levels), curve, `Source` amounts, orb `split`,
  `enchant_levels`. `Profile::xp`, saved as `player_xp <n>` (no version bump).
- `station::enchant_offers/enchant_cost/enchant_levels/enchant` now use `enchant::table_rows/cost/apply`; `enchant`
  takes `&mut Profile` and a surge roll, takes items and XP levels.
- Enchanting table menu: shows "N XP levels (have)", Enchant writes the enchant, plays `EnchantApply` and the burst.

## Verified (and how)
- `cargo test -p orvale_core` passes (new tests for curve, spend, split, table cost). `cargo check -p orvale_game`.

## Not verified
- Not seen running; no capture yet (comes with the HUD PR). No way to earn XP in game yet except a save edit.

## Next
- Orbs (3D, glowing, drift to player) from kills, ores, smelting, skill level-ups; XP bar right of hotbar; level-up
  sound and toast; XP bottle item.
