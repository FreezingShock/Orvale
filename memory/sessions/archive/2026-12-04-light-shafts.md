# 2026-12-04: light shafts underwater (roadmap U2), and roadmap status

Thread: "Advance the rendering roadmap". Branch `claude/project-thread-jv4gna`, cut from `main` at `9d9091c`.

## Checked first (what the roadmap's status is, from code on `main`)
- S1, S2, S3 are in `terrane_core` (`Mesh.cutout`, `Mesh.glass`, bench counts).
- S4 leaf cutout is drawn (`fs_leaf`, `leaf_pipeline`).
- U1 underwater fog is in (`under_mix`, `cam.w`). A caustic term and a first U4 surface are in `water.wgsl`.
- Not started: S5 (the app never uploads `Mesh.glass`; worldgen places no glass), S6 wiring (no `PropLayer` in the
  app; the sprite library is in `crates/orvale/src/sprites.rs`), S11.
- The status table is now at the top of `docs/engine/RENDERING_ROADMAP.md`.

## Changed
- `water.rs`: `ShaftVertex`, `shaft_vertices(pos, wet)`, a `shafts` pipeline (additive, depth tested, no depth
  write), `shaft_chunks` uploaded and removed with the water. 12 shafts per chunk, LOD 0 and 1, chunks with water only.
  `draw` takes `underwater: bool` and draws shafts only then.
- `water.wgsl`: `vs_shaft` (tilts along `-g.sun.xyz`), `fs_shaft` (brightest in the middle, fades at the sides, both
  ends and with distance).
- `render/draw.rs`: passes `g.cam[3] > 0.5` to `water.draw`.
- `capture.rs`: preset `underwater_shafts` (seed 7, (300, 44.5, 110), yaw 0, pitch 0.25).
- Tests in `water.rs`: no shafts for dry or LOD 2+ chunks, count and bounds, same result on every call.
- `docs/engine/RENDERING_ROADMAP.md`: status table. `memory/decisions/2026/2026-12-04-light-shafts.md`.

## Verified
- `cargo test --release -p terrane_core`: passes.
- `cargo test --release -p terrane_app`: 60 passed, 2 ignored. This includes the naga parse and validate test for
  `water.wgsl`, which now covers `vs_shaft` and `fs_shaft`.
- `cargo build --release -p terrane_app`: builds. The one warning is `orvale` `blade` unused, from before this change.
- `cargo fmt --all -- --check`: clean.

## Not verified
- Not seen running. This container has no GPU and no Vulkan driver, so no capture was taken.
- The look (brightness, width, tilt) and the preset position are guesses. The PC capture `underwater_shafts` is the check.
- The cost is not measured. It is 72 vertices per chunk with water, drawn only underwater. The roadmap's per-chunk
  budget of 64 shafts is met with 12.
- Windows and macOS builds are checked by CI, not here.

## Next
- S6 wiring: the largest visible win left (ground grass and flowers). It needs `PropLayer` in the app and per-chunk
  prop lists from `terrane_core::foliage`. That touches `pool.rs` and `worker.rs`, which other threads own, so it needs
  the coordinator to agree the file split first.
- S5 glass renderer: no visible effect until glass is placed in the world.
- The seed is not passed to the renderer, so shaft positions are the same on every seed (see the decision file).
