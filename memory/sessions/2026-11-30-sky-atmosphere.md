# Sky and atmosphere, first PR (atmosphere and fog)

## Made
- `crates/terrane_props/src/atmosphere.wgsl`: `Globals` (with `atmo`), `sky_color` (two-colour gradient shaped by the sun: Rayleigh brightening, Mie halo, dusk band, night floor, biome tint) and `sky_fog`. Fog uses the same sky function.
- `shader.wgsl`, `water.wgsl`, `fine.wgsl`: their own sky and fog copies removed; they call the shared functions.
- `terrane_props/src/lib.rs`: `ATMOSPHERE_WGSL`, `fine_wgsl()`, `GLOBALS_BYTES` = 224.
- `terrane_app/src/sky.rs`: per-biome tint table, eased `SkyTint`, `shader_source`, tests.
- `terrane_app/src/main.rs`: `Globals.atmo`; the camera's biome is looked up per 8-block cell; `sky` and `sky_cell` fields.
- `terrane_app/src/water.rs`: uses `sky::shader_source` in the pipeline and its naga test.
- `terrane_app/Cargo.toml`: depends on `terrane_props`.

## Verified
- `cargo fmt --all` clean. `cargo build --release -p terrane_app` builds (wgpu 24.0.5).
- `cargo test --release -p terrane_props -p terrane_app`: all pass. New tests: tints near white, tint settles on biome, Globals size matches GLOBALS_BYTES, block shader parses and validates with naga (water and props shaders were already tested).
- Headless captures under Xvfb with Mesa lavapipe (software Vulkan, not the PC's GPU), seed 7, presets spawn, far_view, desert_far, ring_water, compared against origin/main built the same way. Looked at the PNGs.
  - After one tuning pass (Rayleigh 0.18 to 0.06, halo 0.55 to 0.40), the spawn view is warmer and closer to the golden sunset. Before it drifted pink-lavender at the top.
  - The sky top is still a little more peach than main's yellow, and the sun glow is tighter. This is a taste call for the PC.

## Not verified
- Not seen running on the PC or a real GPU. Lavapipe is a rough check of colour, not performance.
- GPU cost of the sky per fog fragment not measured yet. The fog now evaluates `sky_color` per world fragment, as before.
- Biome tints are subtle and not yet checked in a biome border.

## Next
- PC: `TERRANE_CAPTURE=preset:spawn,desert_far,ring_water,far_view` to judge the new sky against main. Say if the peach top is too pink.
- Second PR: clouds (scattered cumulus, raymarched, LOD, drift).
- Third PR: day/night cycle, aurora (frequent in cold biomes), medium sun rays.

## Clouds (second commit on the same branch, PR #81)
- `atmosphere.wgsl`: scattered cumulus layer between y 190 and 230, raymarched in `cloud_view` (12 steps, a 3-step light march toward the sun), value-noise fBm with 3 octaves cut at coverage 0.52. Flat cream lit side, blue-purple shade. Fades with distance past 900 blocks.
- Wind drift from `Globals.atmo.w` (sky clock, seconds). `shader.wgsl` `fs_sky` composites clouds over the sky, under the world.
- Preset `sky_up` (plaza, looking up 0.32 rad). Lavapipe capture checked: separate puffs, lit tops, blue-purple undersides.
- Not done: distance or LOD for the cloud march, temporal reprojection, a quality setting, and clouds at dusk and night. Cloud GPU cost not measured (no GPU here).

## Cloud LOD and quality (third commit on PR #81)
- Quality in `Globals.sun.w` (0 off, 1 low, 2 high). Settings key `cloud_quality` in orvale `settings.rs`, default 1 on macOS and 2 elsewhere, clamped to 0 to 2. No menu control yet: the menu thread can add it.
- Distance LOD in the cloud march: samples past 700 blocks use two noise octaves, past 1400 one. Light is marched only inside 600 blocks; farther clouds take a flat light.
- Low: 6 steps, one light step, at most two octaves. High: 12 steps, three light steps.
- Lavapipe captures of `sky_up` and `spawn` at low and high look nearly the same. Saved to `/mnt/project-files/sky/`.
- Not done: temporal reprojection, half-resolution cloud pass, dusk and night clouds. Cost on a real GPU not measured. The coordinator reports 13 fps on a MacBook Air and the Mac thread will capture on a real GPU.

## Mac capture follow-up (fourth commit on PR #81)
- Sky: peach at the horizon, gold above it, blue only near the top (three-stop gradient). The halo is gold. Mac capture said the top was too peach.
- Clouds: isotropic puffs (scale 0.03, was squashed in y, which made streaks), a slow mask gathers them into separate clouds, coverage 0.60. The march starts at a fixed per-pixel jitter, which turns horizon banding into grain.
- Lavapipe captures checked: `sky_up`, `spawn`, `desert_far`. Saved as `*_v2.png` in `/mnt/project-files/sky/`. Not seen on a real GPU.
- Cost: the coordinator reports quality 0 to 1 is the big jump and 1 to 2 is nearly free. The mask adds one noise evaluation per sample.
