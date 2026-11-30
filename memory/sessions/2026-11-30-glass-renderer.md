# 2026-11-30: glass renderer and village windows (S5)

**Changed**
- `terrane_app/src/glass.rs` + `glass.wgsl`: translucent pass after solid/cutout, before water. `ALPHA_BLENDING`, depth write off, compare `Less`, no culling. Alpha `mix(0.35, 0.8, pow(1 - |n.v|, 3))` with a sky-coloured grazing reflection; fog into the sky colour (and underwater fog), copied from `shader.wgsl`.
- Order: chunks far to near by `fine::distance_to_box`. Chunks under 2,000 glass quads (and within 96 blocks) also get their quads sorted far to near, again once the camera moves 0.75 blocks. `Renderer::sort_micros` holds the last `prepare` time.
- Main.rs edits kept small: `mod glass`, a `glass` field on `Gpu`, one `prepare` call and one `draw` call, upload/remove beside water's, one line in the worker. Glass vertices ride in `water::Extra.glass` (one field), so `Msg` is unchanged.
- Village: windows are `Glass`; lit houses keep a lantern in the ground-floor window and get glass upstairs. `village_survives_every_level_of_detail` and the LOD tests still pass (walls are unchanged).
- Capture presets `village_glass` (small cottage) and `village_glass_barn`.

**Verified:** `cargo test --release -p terrane_core -p terrane_app` passes (shader parses and validates, quad sort, unpack). `cargo build --release -p terrane_app` succeeds. fmt clean.
**Not verified:** nothing was rendered (no GPU here). Draw order, look, and sort cost were not seen. The PC should run `TERRANE_CAPTURE=preset:village_glass,village_glass_barn,spawn` and check for wrong layers and that windows read as glass. Glass casts no shadow and is not lit by shadows.
