# Thin fog banks for high and distant views

## Made
- `fog_bank` clips the ray to the fog slab (y 42 to 87) before its four samples, so empty air no longer counts as fog
  (the old march charged 65 blocks per sample from a high eye).
- Thinner with the eye's height (up to 85% less from 36 blocks over the bank's low edge), patchier banks (cover
  threshold 0.46 to 0.70), K 0.035, amount capped at 0.7.

## Verified (and how)
- Lavapipe, seed 7, 8:30 with held fog: shelf_high and water_river_low now match the banks-off views; weather_fog and
  weather_fog_low still show readable banks. /mnt/project-files/weather-fog-storm/fog_thin_check.jpg.

## Not verified
- PC recheck (shelf_high, water_river_low, water_mouth, weather_fog, weather_fog_low, each on and off).

## Next
- If the weather_fog presets look weak on the PC, raise K for ground-level views only.
