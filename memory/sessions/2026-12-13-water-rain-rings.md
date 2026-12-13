# 2026-12-13 Water rain rings and one palette

## Made
- Rain rings on open still water in water.wgsl, reusing `rain_rings` (moved to atmosphere.wgsl), masked by `sky_open`, faded by current and distance. Bead particles on water dropped when on. Toggle TERRANE_WATER_RAIN=off.
- Shared `WATER_PALE` / `WATER_FOAM` constants for streaks, cascade, foam, wet lens.

## Verified (and how)
- Release build on Linux; terrane_app shader tests pass (9). Lavapipe captures `water_coast_low+wx=rain`, on vs off: rings across the bay (/mnt/project-files/water-rain/).

## Not verified
- No GPU bench or PC/Mac look. Roof masking not captured over water. Rings looked a little dense before a 0.75 strength cut (final strength seen only in a lake shot that pointed straight down, not useful).
- Player ripples unchanged (8 rings, water.rs). Waterfall curtain/particles left to the other thread.

## Next
- PC look and bench with rain on; tune ring density.
