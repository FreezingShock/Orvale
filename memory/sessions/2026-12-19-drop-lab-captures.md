# 2026-12-19 Drop captures on a lab plate

## Made
- `orvale_core::drop_lab`: a flat stone plate and brick back wall at (-1100, 180, 1024), built when TERRANE_CAPTURE names a `hud_drops*` preset (worker.rs, like the other labs). The four presets (`hud_drops`, `_close`, `_plank`, `_rarity`) stand on it, so they no longer depend on seed, spawn biome or tree crowns.
## Verified
- Captures on seeds 7 and 5 (lavapipe) show the same drops on the plate; build passes, boundary test run.
## Not verified
- PC GPU run of the new presets.
## Next
- Rerun the drops presets on the PC.
