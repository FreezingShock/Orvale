# 2026-12-12 Water overhaul

## Made
- High-path water (default where the surface can be copied): the main pass is copied to `scene_tex`, then water draws
  with the depth buffer read-only. Per pixel: refraction of the bed, bed caustics cut by the sun's shadow, per-channel
  absorption, Schlick Fresnel sky reflection, contact foam where things stand in the water. The surface is flat with
  pixel-snapped normals (8 a block); caustics and foam sit on the 16-per-block texel grid. `TERRANE_WATER=low` keeps the
  old sheet.
- Underwater: one fog (`under_color` / `under_mix` in `atmosphere.wgsl`, shared by world, sky, half sky and fine props),
  Snell's window from below, bed caustics, and world-space light shafts (`fs_shafts`, shadow-mapped). The broken
  screen-space god rays no longer run underwater (`godrays.rs/.wgsl` untouched; the sky thread owns them).
- `cam[3]` is now the drawn surface height over the eye (0 in air), from the body or, in captures, the camera cell.
- Water LOD: coarse chunks drew the sea at the wrong height (level 5 at 64, not 48); the top coarse water cell is now a
  flow block of the right amount (`tests/coarse_water_level.rs`). Vertex level of detail no longer shares bits with
  block light (far water read lantern-lit and crossfaded on the wrong level). Water chunks are frustum-culled.
- Open-water top quads merge (`merge_open_tops`, loose rule on the high path): 1,304,700 to 280,218 water vertices on a
  seed 7 load. `TERRANE_WATER_MERGE=off` for A/B.
- Ramps (`Mesh::water_ramps`): where a neighbouring surface is lower (water up to two cells down, or dry ground right
  under the layer) the corner drops to it, top and side faces alike. The river mouth 2-block step is now a slope with
  pixel cascade streaks. `TERRANE_WATER_RAMP=off` for A/B.
- Rings where a body crosses the surface (wading, swimming at the top). Solid figure triangles draw before the water
  copy, so figures in water are seen through it.
- Core `Player::water_top`. Presets `water_coast`, `water_coast_low`, `water_under`, `water_under_up`, `water_far`,
  `water_lod`, `water_mouth`, `water_mouth_top`; old `underwater*` presets moved into the bay. Input script
  `water_wade.input`. Doc `docs/engine/WATER.md`.

## Verified (and how)
- `cargo test --release -p terrane_core` (49 suites), `-p terrane_app` (342), clippy on core clean, boundary test.
- Headless lavapipe captures of every preset above, before/after; ramp on/off at the seed 7 mouth (-234, -64).
- Merge on/off pixel diff: at most 238 of 921,600 pixels (far triangle edges).
- Proxy bench (lavapipe, 1280x720, seed 7, median settled p50): `shelf_high` 224.5 to 184.3 ms after the merge,
  `sea_low` 721.9 to 636.2 ms. Main before the overhaul: 238.6 / 724.5 ms. Software render, not a GPU number.

## Not verified
- No real GPU run. GPU check pending: water presets, `TERRANE_WATER=low` vs high, `TERRANE_WATER_MERGE=off`,
  `TERRANE_WATER_SHAFTS=off`, `TERRANE_WATER_RAMP=off`.
- Frame copy on Mac (Metal surface COPY_SRC); falls back to low if missing.
- The cascade look in motion (streaks move with time; seen only as stills).

## Next
- PC bench through the PC thread; if the frame copy costs over ~0.5 ms at 1440p, copy only the water's screen box.
- Foam at the foot of a cascade; ramps on taller falls (more than two cells) still show a wall.
- Removed the dead underwater branch from `godrays.wgsl` and the `underwater` argument of `godrays::Pass::run` (#1029 had merged).

## Player notes
- Water is clear now: you see the stepped bed, light nets on it, and the sky reflected at a glance.
- Underwater has soft teal fog, light shafts from the surface, and the world above seen through a circle overhead.
- Rivers that met the sea with a wall of water now run down a short white cascade.
- Wading or swimming at the top makes rings.
