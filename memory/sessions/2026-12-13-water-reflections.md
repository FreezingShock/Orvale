# Water reflections (screen-space), Nate's lighting pick 6

## Made
- `water.wgsl` `ssr` / `ssr_screen`: the reflected ray marches the high path's frame copy and depth (20 steps growing
  1.3x from 0.4 + 1.5% of the distance, then 4 halvings). Thin-object check (behind by less than the step), sky and
  off-screen fall back to the sky colour, fade at the screen edge and the last steps. Calmer normal (55% toward up).
- Runs only where Fresnel > 0.04, within 160 blocks, not on poured water. A hit is held to at least 0.38 reflectivity,
  eased in over fres 0.04 to 0.15, so a bank across a clear lake reads.
- Look bit `REFLECT` (32) in `look.rs` / `LOOK_REFLECT` in atmosphere.wgsl; `TERRANE_WATER_REFLECT=0` turns it off,
  `TERRANE_LIGHTING=old` too.

## Verified (and how)
- `cargo test --release -p terrane_app` (378), boundaries test.
- Lavapipe on/off captures, seed 7 lake at x -240 z -368 (script shots lake_low_w, lake_mid_w, lake_wide):
  /mnt/project-files/lighting-overhaul/5_water_reflections_off_on.jpg (left off, right on).
- Lavapipe GPU timer: water pass 20.4 to 20.9 ms off, 25.8 to 27.4 ms on, lake views (about 1.5% of the frame);
  open sea unchanged (nothing to mirror, march exits early).

## Not verified
- Real GPU. Water does not mirror water (not in the copy); things off screen are missing from the mirror (SSR limit).

## Next
- PC bench (`gpu_water` with and without `TERRANE_WATER_REFLECT=0`). Nate's look check.

## Player notes
- Lakes and rivers now mirror the banks, trees and houses around them when you look across the water.
