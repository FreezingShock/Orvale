# Sky, day-night and seasons (thread "Build dynamic sky, day-night and seasons")

## What changed
- `terrane_core::sky`: the world clock (`WorldTime`, `Calendar`): hour, day, season, smooth season weights, sun and moon directions on a latitude orbit, moon phase. 9 tests.
- `terrane_app/src/atmosphere.wgsl` (new): the one copy of the globals, the sky gradient, light colours, ambient, fog, season recolour, stars, constellations, galaxy, aurora, moon, volumetric clouds, flat cirrus and overcast, sun shafts, falling snow. Put in front of `shader.wgsl`, `water.wgsl` and the actor shader by `crate::with_atmosphere!`. The old copies of `sky()` and the light constants in shader.wgsl, water.wgsl and actor.wgsl are gone (actor.wgsl: four call sites only).
- `Globals` grows from 208 to 288 bytes: `sky_sun`, `sky_time`, `season`, `moon`, `tint`. `sun` is now the light direction (sun or moon) with its strength in w; `fwd.w` is the viewport height.
- The sky pass now draws after the opaque world with a LessEqual depth test, so only sky pixels pay for it. A blended snow pass draws after the water.
- The shadow map is redrawn when the light turns by about 0.4 degrees (`app/sky.rs`, `LIGHT_STEPS`).
- Mesher: bits 6-7 of the vertex alpha carry the season mode (1 full recolour, 2 winter snow only). See `season_mode` in `mesh.rs`.
- `app/sky.rs` (new): clock stepping, biome tint easing, uniforms, the time panel (Y), the date pill, capture presets.
- `orvale::seasons` (names, calendar, start time, clock text, `period()` for "Dawn", "Dusk" and so on), `orvale::sky_look` (biome tints), `/time` and `/season` in `orvale::commands`, `cloud_quality` in settings.
- Capture presets: `sky_noon`, `sky_golden`, `sky_dusk`, `sky_night`, `sky_aurora`, `sky_clouds`, `sky_rays`, `sky_dawn`, `season_spring|summer|autumn|winter`, `season_woods`, `time_panel`. Any preset takes `+h=<hour>` and `+d=<day of year>`.

## Verified
- `cargo test --release -p terrane_core -p orvale -p terrane_app` pass, including naga validation of the block+atmosphere+actor shader and the water shader, and a Globals size check.
- `cargo build --release -p terrane_app` (wgpu 24) builds on Linux. Clippy on terrane_core: same 4 warnings as main (anim.rs), none new.
- Headless captures under Xvfb with Mesa lavapipe, seed 7, all 14 presets above: sky, night, aurora, clouds, shafts, panel and the four seasons look as intended. Copies in the project files (`sky-v2/engine/`, not committed).

## Not verified
- Not seen on a real GPU or on the PC. GPU cost of the clouds and the sky pass is unmeasured; lavapipe says nothing about speed.
- World generation is untouched (no new work per chunk), so load time should not change; the bench was not run.
- The world time is not saved yet: every start is Autumn day 1, 8:30 AM.
- The pause menu chips (menus thread) can read `orvale::seasons::period(hour)` and `season_name(&time)`; not wired here.
- Grass tufts and other fine-voxel sprites keep their summer colour.
