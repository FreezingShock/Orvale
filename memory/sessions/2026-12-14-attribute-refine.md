# 2026-12-14 Refine attribute display and function

## Made
- Toast/tier-card stat buffs no longer show % (flat integers); Breaking Power dark green; Foraging/Farming Fortune gold (with Mining Fortune).
- Reach moved to Combat; Pressure Resist removed (Delver prefix now Defense, companion perk now Respiration).
- Regeneration is now "Health Regen": red, Body group right after Health, base 3 a second (REGEN_BASE 0).
- Every Wisdom raises incoming XP for its skill (Combat and Fishing award sites; Enchanting already did).
- Mining/Foraging/Farming Fortune base 100: 100 = 1 drop, 200 = 2, 150 = 1 plus 50% a second. Applies to ores/stone, logs (Trunk), wheat.

## Verified
- cargo test -p orvale_core: 1090 pass. terrane_app NOT compiled here (no alsa); CI checks it. Not seen running.

## Not verified / audit
- Respiration, Speed, Attack Speed, Breaking Power, XP Gain have no gameplay consumer found; Mining collection stats are not in Stat totals (mining_mods path only). Mining/Foraging/Farming XP awards not found.

## Next
- Wire the unconsumed stats; Chop Power -> Sweep is a separate thread.
