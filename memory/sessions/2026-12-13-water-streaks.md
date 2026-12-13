# 2026-12-13 Water streaks

## Made
- Current streaks in water.wgsl: lanes along the flow, water-tinted (pale aqua), replace the white square flecks; cascades tinted too. Toggle TERRANE_WATER_STREAKS=off (Params.t.w). Presets water_river, water_river_low, water_lake, water_ocean. Doc: docs/engine/WATER.md.

## Verified (and how)
- Built on Linux; headless lavapipe captures, on/off, seed 7: flecks gone, streaks run with the flow in rivers; lake and ocean frames show no streaks (shots in /mnt/project-files/water-streaks/).

## Not verified
- No GPU bench (software renderer only; the change adds ~15 ALU ops on flowing top pixels, none elsewhere). No PC/Mac look. Did not run cargo test.
- Lake outlets: the current is zeroed inside lakes by terrane river_current (generation, not touched); the river leaving a lake gets streaks.

## Next
- PC GPU check of presets; tune streak density/brightness by eye.
