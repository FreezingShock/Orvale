# Lighting overhaul: moonlit night, golden hour, god rays v2, bloom and grade

## Made
- `look.rs`: look bits in `Globals.look` (x = bits, y = moon light): NIGHT, GOLDEN, LEAF_GLOW, HAZE, SHOULDER. Each
  off restores the old math exactly (`look_f` mixes in `atmosphere.wgsl`). `TERRANE_LIGHTING=old` turns all of it off.
- Night: navy ambient scaled by the moon (`moon_light` from `sky.rs`, full moon brighter than new), darker night sky
  and clouds, cooler moon light. Lanterns now carry the warm light.
- Golden hour: hotter low sun, lilac sky ambient at dawn and dusk, slight winter cool tint.
- Backlit leaves (`shader.wgsl` `shade()`) and seasonal plants (`fine.wgsl`): warm glow looking toward the sun,
  shadowed and cut by overcast.
- Haze in `sky_fog`: warm sunward glow, bluer away, a little extra density; highlight shoulder (soft knee 0.82).
- God rays v2 (`godrays.rs` / `godrays.wgsl` `fs_ray_mask`, `fs_ray_blur`, `fs_ray_comp`): quarter-res mask,
  half-res radial march, full-res soft composite with darker shadow lanes over the sky. `TERRANE_GODRAYS_V2=0` = old.
- Post pass (`post.rs`, `post.wgsl`): 5-level bloom + grade (S curve, split tone, night rod shift that keeps warm
  pixels warm, vignette, blue-purple floor, dither). After the hand, before HUD shapes. Toggles TERRANE_POST/BLOOM/GRADE.
- GPU timer buckets `godrays` and `post` (`gpu_time.rs`). Capture modifier `+face_sun[=lift]` (`sky.rs`).

## Verified (and how)
- `cargo test --release -p terrane_app` (377 pass), terrane_props tests, terrane_core tests incl. boundaries; fmt.
- Before/after captures on lavapipe, same binary with `TERRANE_LIGHTING=old TERRANE_GODRAYS_V2=0` as before:
  /mnt/project-files/lighting-overhaul/ (1_dawn_noon_golden, 2_night, 3_rays_leaves, 4_weather_tavern).
- Lavapipe GPU timer, 960x540, 4 poses: god rays v2 13.6 to 14.1 ms vs old 36 to 40 ms (about 2.8x cheaper); post
  8.0 to 8.7 ms (about 2.4% of a ~350 ms lavapipe frame). Night poses run no rays.

## Not verified
- Real GPU: nothing seen on the PC or Mac. Lavapipe ratios are only a guide; the PC bench must give ms for
  `gpu_godrays` and `gpu_post` (`TERRANE_GPU_TIME=1`) with and without `TERRANE_GODRAYS_V2=0` / `TERRANE_POST=0`.
- Night brightness on a real monitor (forest and meadow at 23:30 are dark navy on lavapipe).

## Next
- PC bench and Nate's look check; tune `NIGHT_AMBIENT` if night reads too dark.
- Dim rays by the weather thread's rain value once it lands; maybe an Options switch for bloom.
- Water reflections: own PR, toggle, on/off photos (Nate's pick 6).

## Player notes
- Nights are darker and bluer, brighter under a full moon; lanterns glow warmer.
- Sunrise and sunset are warmer, with soft god rays spilling past hills, trees and clouds.
- Leaves glow when the sun is behind them. Distant land fades into a light haze.
- Bright lights bloom softly.
