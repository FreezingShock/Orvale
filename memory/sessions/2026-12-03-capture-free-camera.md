# Scenery captures without the dwarf

## Made
- Capture runs never draw the player's own figure; the HUD shows only on `dwarf_*` showcases. Scenery presets
  (far_view, spawn, ring_water...) are free-camera shots again.
- Preset `near_far`: four frames (near_far_0..3) drifting high over the plaza toward the horizon, to check distant
  depth flicker with the 0.1-block near plane.

## Verified
- Xvfb capture: far_view has no figure or HUD; near_far_0..3 show no visible flicker at distance (software Vulkan,
  so recheck on the PC GPU). dwarf_lineup still shows the dwarves and bar.

## Not verified
- Flicker on the PC's GPU; play feel (unchanged here).
