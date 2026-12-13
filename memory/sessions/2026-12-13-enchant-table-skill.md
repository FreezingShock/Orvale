# 2026-12-13 Enchanting table: skill XP, wisdom, feedback

## Made
- The table screen and rules already existed (#1044, #1098). Gaps closed: `station::enchant` now passes the player's Enchanting Wisdom (`stats::totals`) to `enchant::apply` (was 0.0), so Wisdom raises the skill XP.
- Table column shows an "Enchanting <level>" bar above the button, and the result line reads "+N Enchanting XP" (and "Enchanting Lv N!" with the level-up sound on a level-up).
- Core test: a table enchant adds exactly the reported XP to `profile.enchanting`.

## Verified (and how)
- `cargo test -p orvale_core station`: 11 passed.

## Not verified
- `orvale_game` menu code NOT compiled here (the container lacks alsa, so the app crates do not build); CI is the first compile. Not seen running, no capture or input script run.
- Anvil combining or repairing: Nate said none, so untouched.

## Next
- Table "bind to book" toggle (`book::bind`) still has no screen.
- Capture the table with the new bar (extend station_blocks.input) on the PC.
