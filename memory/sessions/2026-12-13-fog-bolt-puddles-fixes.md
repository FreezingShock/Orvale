# Fix fog/bolt/puddle presets after the PC check (#1232 follow-up)

## Made
- Toggles now win over presets: `TERRANE_FOG_BANKS=off` clears a held fog, `TERRANE_LIGHTNING=off` draws no bolt in `weather_bolt`.
- `set_preset` resets flash, bolt, restrike and queued thunder, so a bolt held for one shot no longer lights the next preset
  (this was the white-out in `weather_puddles` when run after `weather_bolt` in one launch).
- Puddle sky reflection toned down (0.18+0.45*fres -> 0.10+0.30*fres).

## Verified (and how)
- `cargo test --release -p terrane_app --lib`; lavapipe captures of the four presets run in one launch, toggles on and off:
  /mnt/project-files/weather-fog-storm/fix_on_off.jpg (fog differs, no bolt when off, no white-out).

## Not verified
- PC recheck of the same four presets (queued via the coordinator).

## Next
- Fog height range on other seeds and biomes.
