# Juicy feedback tune (12 Dec 2026)

## Made
- After the PC check of #1112 (~0.2 ms; level-up glow fine): crit edge glow 0.55 -> 0.75 with a 0.12 s hold (`Hud::edge_hold`).
- Block-break chunks bigger (0.11/0.15/0.19) with a brighter fourth shade.
- Level-up spiral doubled to 56 motes.
- Edge glow now drawn from the chat/HUD pass even with the HUD hidden, so captures show it.
- Presets `juicy_glow_<pct>` (level up) and `juicy_critglow_<pct>` (crit).

## Verified (and how)
- Release build, character_fx tests, headless lavapipe captures of break, level up and both glows.

## Not verified
- Real GPU look of the tuned values.

## Next
- PC: run `juicy_break_8`, `juicy_levelup_45`, `juicy_critglow_10`, `juicy_glow_0`.
