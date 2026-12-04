# Lighting tuning after the PC captures of #150

## Made
- Lantern light: falloff reach 11 to 7 blocks, smoothstep falloff (no hard ring), tint cooler (1.00, 0.74, 0.50), gain 1.8 to 1.4. Fixes pools spreading over the plaza and grass, and the pink cast.
- Occlusion: `AO_SHADE` lightened from (0.60, 0.56, 0.76) to (0.80, 0.77, 0.88). Creases read softer; still blue-purple, never black.

## Verified
- Headless captures on lavapipe (`night_village`, `noon_village`, `shadow_close`), looked at each.
- Diagnostic: with occlusion off (`AO_SHADE` = 1), the noon cairn spikes and the bright plaza rim stay. So neither comes from occlusion.

## Not verified
- The PC GPU. Nothing seen on the PC from this change yet.

## Findings, not changed here
- The bright rim is the marble ring. `village.rs` (around line 526) makes the outer 1.4 blocks of the plaza `Marble` on purpose. It is a palette/design choice, not lighting. Options for Nate: a slightly darker marble in `block.rs` COLORS, or leave it.
- The dark spikes on the cairn steps at noon are cast shadows of the upper tiers under the high noon sun, not occlusion. Fixing them is a shadow-map task (the shadow grid and bias in `shadow()`), not this PR.
