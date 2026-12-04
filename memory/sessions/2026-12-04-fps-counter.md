# FPS counter in the top left, and the sharp plate pair (4 Dec 2026)

**Asked by:** Nate, via the coordinator: "add an fps counter to the top left, in theme", then "make number smaller"
and "make them both the same theme" (the FPS plate and the season pill, both sharp, with the star icon kept and made
sharp).

## What changed

- `crates/terrane_app/src/hud/fps.rs` (new): `FpsMeter` keeps the frame time, smoothed over about 0.5 s
  (`1 - exp(-dt / 0.5)` per frame). Bad steps (zero, negative, NaN, infinite) are skipped. `show(ctx, meter, look)`
  draws the plate in the top left with `menu::plate::panel`, the sharp plate style the season pill now uses. The
  numerals are 16 pt (down from 24), with a gold diamond, a muted "fps" label and the frame time in ms. The file takes
  its colours and sizes from a `Look` the caller fills in, so it names no game look and is not in `KNOWN_BREAKS`.
- `crates/terrane_app/src/app/chat_keys.rs`: builds the `Look` from the theme and draws the counter in the shared egui
  pass, after the toasts.
- `crates/terrane_app/src/app/sky.rs`: the season pill (season icon, season, day, time) draws its plate with
  `plate::panel` instead of the rounded pill. The autumn icon is now a sharp five-point star, drawn as triangles from
  its centre. It is the same icon in the season panel.
- `crates/terrane_app/src/hud/mod.rs`: `pub mod fps;`.
- `crates/terrane_app/src/app/mod.rs`: `fps: FpsMeter` field on `App`.
- `crates/terrane_app/src/app/frame.rs`: each frame ticks the meter with the raw time between frames (the pacer's
  smoothed step still moves the camera). `fps_shown()` returns the setting in play, and in capture only for the
  `fps_*` presets.
- `crates/orvale/src/settings.rs`: `show_fps` (default on), read and written as `show_fps`, with a round-trip test.
- `crates/terrane_app/src/menu/options.rs`: "FPS counter" toggle at the bottom of Options > Interface.
- `crates/terrane_app/src/capture.rs`: `fps_counter` preset (the spawn view, counter on).
- `crates/terrane_core/tests/boundaries.rs`: no change from main. `hud/fps.rs` is not listed, and the file does not
  name the game. The decision file for the earlier known break was deleted.
- `docs/REFERENCE.md`: `fps_counter` in the preset list.

## Verified

- `cargo fmt --all -- --check`: clean.
- `cargo test --release -p terrane_core -p terrane_app`: all pass, including the boundary check and the six FPS unit
  tests.
- `cargo build --release -p terrane_app`: no warnings.
- Headless capture under xvfb with software Vulkan (lavapipe): `preset:fps_counter` shows the FPS plate and the
  season pill with matching plates and the sharp star. The numbers are software-rendered (about 4 fps, 250 ms a frame),
  so they mean nothing there.

## Not verified

- The numbers. They need a look on the PC, in play, with vsync on.
- Windows and Mac builds: CI covers both.
- The Options > Interface page: one more row moves its layout, so the `options_interface` reference frame moves.
- The pill's place: the code centres it at the top of the screen. The capture shows it top centre. Nate's note read
  "top middle, but top right is fine"; it was not moved.
- The sharp star and plate on the PC display, and whether Nate wants square corners instead of the bevelled cut. The
  shared style is the sharp bevel from `menu/plate.rs`, not square corners.
