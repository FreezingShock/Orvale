# 2026-12-10 Cache the item tooltip width

## Made
- `hud_tip::cached_tip_width` keeps the tooltip width in egui temp memory under a hash of rarity, kind, name, stat lines and parts, set key, ability and UI scale. Before, every open tooltip re-laid-out every stat row's text each frame.

## Verified (and how)
- Builds; headless captures of hud_tip_stats and hud_tip_verdant at 2560x1440 are pixel-identical in the tooltip area to the previous build.

## Not verified
- No frame-time measurement (headless lavapipe only), so the saving itself is unmeasured. egui also caches galleys, so it may be small.

## Next
- Measure on the PC if the tooltip ever shows in a profile.
