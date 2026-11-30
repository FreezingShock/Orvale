# Sky and fog live in one shared shader file

Status: Decided

## Decisions
- The sky, fog and the `Globals` struct live in `crates/terrane_props/src/atmosphere.wgsl`. Rust prepends that file to the block shader (`shader.wgsl`), the water shader (`water.wgsl`) and the fine-prop shader (`fine.wgsl`). WGSL has no include, so this is the one place to edit the sky (Decided)
- `terrane_app` depends on `terrane_props` for the atmosphere text only (`terrane_props::ATMOSPHERE_WGSL`). `sky::shader_source` joins it to each shader (Decided)
- `Globals` gained a trailing `atmo: vec4`. It holds the per-biome sky tint in xyz, with ones meaning no tint. `terrane_props::GLOBALS_BYTES` is 224 now (Decided)
- Fog takes the sky colour in its own direction, from the same `sky_color` function as the sky pass. So the fog always matches the sky behind it (Decided)
- Biome tint is set from the camera's biome. It is read from `Terrain::column` only when the camera crosses an 8-block cell, then eased about a second (Decided)

## Why
- Five copies of the sky had to stay in step by hand, and PITFALLS.md already recorded the sky drifting between shaders. One file removes that risk.
- The coordinator asked for the sky in its own files, away from the main.rs split that other threads are waiting on.

## Open
- Not seen running on the PC. The lavapipe captures are a rough check only (see the session log).
