# 2026-12-12 reforge overhaul

## Made
- 69 reforge prefixes (was 22) with grades Common to Legendary, five tool families, trade-off bonuses and a use
  line each. Tooltip line `Name reforge (Grade): use` (tip.rs). Doc: docs/game/REFORGES.md.
- Anvil API unchanged (`total_weight`, `pick_prefix`).

## Verified
- `cargo test -p orvale_core` (868 pass), `cargo test -p terrane_core`. App crates not built here (no ALSA in the container); CI builds them.

## Not verified
- Tooltip not seen on screen; balance unplayed.

## Next
- Anvil thread: show grade colour (`Grade::rarity`) on the roll result.
- Balance pass once combat and gathering use these stats.
