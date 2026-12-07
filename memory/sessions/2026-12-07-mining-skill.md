# Session 2026-12-07: Mining skill (collections, attributes, tiers)

## Made
- Ten Mining collectables, keys stable (other threads build on them):
  | Item | Key | Source |
  | --- | --- | --- |
  | Cobblestone | `cobble` (block item) | breaking cobble blocks |
  | Sand | `sand` (block item) | breaking sand blocks |
  | Coal | `orvale:coal` | coal ore (`coal_ore`) |
  | Iron Bars | `orvale:iron_bars` | iron ore (`iron_ore`) |
  | Gold Bars | `orvale:gold_bars` | gold ore (`gold_ore`) |
  | Lapis Lazuli | `orvale:lapis_lazuli` | gravel, 1 in 12 (bonus) |
  | Glowstone Dust | `orvale:gem_dust` (name changed, key kept) | glowstone, 1 in 3 (bonus) |
  | Spark Dust (proposed name, Nate to confirm) | `orvale:redstone_dust` | dark stone, 1 in 8 (bonus) |
  | Diamond | `orvale:diamond` | dark stone, 1 in 80 (bonus) |
  | Emerald | `orvale:emerald` | gold ore, 1 in 60 (bonus) |
- Ores now drop bars or coal, not themselves. Stacks use the existing 99 limit.
- Mining attributes (page and formula share `profile_page::value`): Mining Speed 0.45%/level,
  Breaking Power 0.45%/level (ores only), Mining Fortune 0.2%/level (extra copy of a Mining drop),
  Ore Luck 0.2%/level (scales the rare bonus rolls). Mining Increase and Stone Yield removed.
- Tier ladders (tiers I to V at 10/50/200/500/1500). Stat rewards are derived from claimed tiers on every
  load (`pipeline::mining_mods`), not stored. Break speed, drops and Collections counts are wired.
- Breaks now record Collections counts (before this, only button presses did).

## Proposed numbers (for Nate to approve)
Stat rewards are whole percent per tier. Ladders are in `gameplay/collection.rs` (`MINING_ITEMS`).
Cobblestone: Mining Speed 1,1,2,2,3. Sand: Fortune 1,1,2,2,3. Coal: Breaking Power 1,1,2,2,3.
Iron Bars: Breaking Power 1,2,2,3,3. Gold Bars: Fortune 1,1,2,2,3. Lapis: Ore Luck 1,1,2,2,3.
Glowstone: Ore Luck 1,1,1,2,2. Spark Dust: Ore Luck 1,1,2,2,3. Diamond: Fortune 1,1,2(+Luck 1),2,3(+Luck 2).
Emerald: Ore Luck 2,2,3,3,4.

## Verified
- `cargo test --release -p orvale_core`: 425 pass.
- `cargo test --release -p terrane_app`: 206 pass. `cargo check --release -p terrane_app`: 0 warnings.
- `cargo test --release -p terrane_core` passes (boundary guard included).

## Not verified
- Not seen running. No GPU or screen check. Icons are drawn but not looked at in the game.
- Screenshots not captured yet.
- Recipe tier rewards: none authored (no Mining recipes exist). Recipe reward type is data only.
- Old Mining placeholders Iron Ore and Clay were removed from Collections (Clay is not on Nate's list).
- The Profile page shows level-based values only; collection rewards are not shown on the page yet.
- Overlap: Mining Fortune and the existing Double Ore Chance perk both add extra drops. Needs Nate's call.

## Next
- Nate: confirm the redstone name (Spark Dust is a proposal) and the numbers above.
- Message the ore chain thread ("Design the ore and gear progression chain") when this merges, with the key table.
