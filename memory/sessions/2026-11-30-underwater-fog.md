# Underwater depth fog and tint (roadmap U1)

## Made
- `main.rs`: `Globals.cam.w` is 1.0 when the eye is below the water surface (`SEA + 0.88`), else 0.0. One expression.
- `shader.wgsl`, `water.wgsl`: same `under_mix` function. Fog `1 - exp(-0.03 * (1 + 0.03 * depth) * dist)`, colour
  teal (0.10, 0.34, 0.42) easing to deep blue (0.06, 0.22, 0.38) with depth, lit colour tinted (0.55, 0.85, 1.0) first.
  Nothing goes black; the blue-purple lit shade is only tinted, not replaced. Sky pass shows teal murk, lighter upward.
  `water.wgsl` hooks in through `fog_mix`, so the surface and the props both get it. `shader.wgsl` edit is two
  small `if` branches in `fs_main` and `fs_sky` (overlaps the seams thread: rebase on conflict).
- `capture.rs`: presets `underwater` and `underwater_up` (seed 7, east of the beach).

## Verified
- `cargo build --release -p terrane_app` builds. `naga` validates both shaders. rustfmt clean.

## Not verified
- Not seen running (no GPU in the cloud). Density, colours and the preset positions (chosen from `base_height`
  along z=110, so about 3 to 5 blocks of water) need a look on the PC. Lakes and dry land below sea level count as
  underwater when the eye is below 47.88; none checked.

## Next
- Retuned after the PC capture: density 0.01, and the surface from below shows a sky window (Snell cone) and a bright band outside it (water.wgsl `fs_surface`, a small first cut of U4).
- PC: `TERRANE_CAPTURE=preset:underwater,underwater_up`, tune `UNDER_DENSITY`. U2 light shafts, U4 surface from below.
