# 2026-12-13 Underwater colours from the surface palette

## Made
- WATER_SHALLOW/DEEP/ABSORB moved to atmosphere.wgsl; surface (water.wgsl) and underwater fog (under_fog_c/under_deep_c/under_ext_c) both derive from them. Toggle TERRANE_WATER_UNITE=off (g.grid.w bit 5).

## Verified (and how)
- Release build, shader tests (9). Lavapipe captures water_coast, water_line, water_under, water_under_up, on vs off: max channel diff 23/255, underwater slightly bluer and clearer (/mnt/project-files/water-rain/unite/).

## Not verified
- No GPU look or bench (adds one uniform select per fog call). Night underwater not captured.

## Next
- PC look, tune the 0.6 / 0.4 factors by eye.
