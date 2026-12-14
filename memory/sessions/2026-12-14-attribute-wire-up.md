# 2026-12-14 Wire up unconsumed attributes

## Made
- Speed (base 100) now scales player movement (input.speed x Speed/100, min 0.1).
- Attack Speed (percent) quickens attack strokes (attack update dt x (1 + AS/100)).
- XP Gain (percent) adds to Wisdom on every skill XP award (`stats::xp_with_wisdom`).
- Mining Speed and Breaking Power from gear, talismans, companions and enchants now feed `pipeline::mining_mods`.

## Verified
- cargo test -p orvale_core --lib: 1090 pass. terrane_app not compiled here (no alsa); CI checks. Not seen running.

## Not done / next
- Respiration: no drowning/air mechanic exists, so nothing to scale yet.
- Mining collection rewards and level attributes are still not in Stat totals (mining_mods path only).
- Mining/Foraging/Farming skill XP awards were not found; Wisdom only matters for Combat, Fishing and Enchanting until those exist.

## Added later
- Mining level attributes and Mining collection rewards now enter Stat totals (`stats::mining_parts`); `mining_mods` reads Speed, Breaking Power, Fortune back from the totals (no double count).
- Breaking a Mining block, log or wheat awards 2 skill XP (`award_skill_xp`), so Mining/Foraging/Farming Wisdom and XP Gain apply. The number 2 is a placeholder for balance. Earlier note that no award existed is correct: those skills only gained XP from button presses.
