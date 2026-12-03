# Split terrane_app main.rs into modules

## Made
- `main.rs` is now the module list and `main()`. The rest moved, with no logic change:
  - `app/mod.rs`: `App` state, `run()`, seed change, settings, pause menu, winit event handler.
  - `app/frame.rs`: `frame()` in order, `capture_pose()`, `update_player()` (the player step, split out of the frame).
  - `app/input.rs`: `Input` (held keys, mouse capture, movement direction), `on_key`, `on_click`, `on_look`, `grab`.
  - `player.rs`: `Player` (eye, yaw, pitch, basis, look). Walk and sprint speeds named.
  - `worker.rs`: world thread (`Cmd`, `Msg`, `start_world`, `worker`, `covered`), dig moved into `dig()`.
  - `mesh.rs`: `Vertex`, leaf and shell constants, `expand`.
  - `render/mod.rs`, `render/setup.rs` (`Gpu::new`), `render/draw.rs` (`Gpu::draw`), `render/shadow.rs` (shadow matrix and tests).
- Visibility: `Gpu`, `Globals`, `Vertex` and the pipeline helpers are `pub(crate)`. Child modules keep private helpers.
- `cargo fmt --all` as its own commit (e6cf1b1), so `lint` is green.
- `water.rs` imports `make_pipeline` from `render` and `Vertex` from `mesh`. `shader.wgsl` is included as `../shader.wgsl`.
- New `docs/engine/APP_STRUCTURE.md`: module map, per-frame order, gameplay hook points.
- `PITFALLS.md`: the shared-file list now names the new files.

## Verified
- `cargo build --release -p terrane_app --locked`: builds, no new warnings in `terrane_app`.
- `cargo test --release -p terrane_app --locked`: 29 passed (same count as before the split).
- `cargo fmt --all -- --check`: clean.
- Capture presets (lavapipe, xvfb): seven seed-7 presets ran on both builds.
- `shadow_close` is byte-identical across every run of both builds.
- `spawn`, `ring_water`, `underwater` are NOT deterministic on origin/main itself: two baseline runs differ
  by the same amount as baseline against split (about 1,500 px on spawn, 95k to 100k on ring_water,
  about 200k to 270k on underwater). Raising the shot wait from 3 to 400 frames (scratch build only, not
  committed) did not remove it. So a PNG comparison cannot prove equality for these presets on lavapipe.

## Not verified
- Byte-identical captures for `spawn`, `ring_water`, `underwater` (the baseline is itself not repeatable; see Verified).
- The cause of the run-to-run noise is not known. Likely the world thread and the frame loop racing (the shot is
  taken after a fixed frame count, and `Msg`s drain 48 per frame). Worth a look: a capture that depends on timing
  cannot be a proof.
- Anything on the PC GPU, Windows or macOS builds (CI runs those).
- Docs outside the new file still say `main.rs` in places: `PERFORMANCE.md`, `RENDERING_ROADMAP.md`, `FINE_VOXELS.md`, `FOLIAGE.md`. The roadmap thread should update them.

## Next
- Confirm the capture comparison (see the PR body).
- Once merged, tell the coordinator that the roadmap sections can wire into `app/frame.rs`, `render/draw.rs`, `worker.rs`.
