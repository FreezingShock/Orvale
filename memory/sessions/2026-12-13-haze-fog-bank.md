# Aerial haze steps back under a morning fog bank

## Made
- `atmosphere.wgsl` `sky_fog` (LOOK_HAZE block): the sunward glow, bluer tint and extra haze density scale by
  `1 - 0.8 * g.wx2.z`, so the haze never stacks on a fog bank (#1232). No change when there is no fog bank.

## Verified (and how)
- Lavapipe, seed 7, shelf_high / water_river_low / water_mouth at 8:30: the PC's washout is the fog banks themselves
  (same with `TERRANE_LIGHTING=old TERRANE_GODRAYS_V2=0`, clean with `TERRANE_FOG_BANKS=off`). Sheets
  /mnt/project-files/lighting-overhaul/washout_cause_lavapipe.jpg and haze_vs_fogbank_fix.jpg. terrane_app tests.

## Not verified
- The white speckles the PC showed: GPU-only, not on lavapipe. PC toggle sweep requested (POST, BLOOM, GODRAYS_V2,
  LIGHTING=old, FOG_BANKS) to find the cause.

## Next
- Fog bank thickness from high views belongs to the weather thread (told). Speckle cause after the PC sweep.
