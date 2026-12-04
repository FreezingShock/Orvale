# FPS counter in the top left (4 Dec 2026)

**Asked by:** Nate, via the coordinator: "add an fps counter to the top left, in theme."

## What changed

- `crates/terrane_app/src/hud/fps.rs` (new): `FpsMeter` keeps the frame time, smoothed over about 0.5 s
  (`1 - exp(-dt / 0.5)` per frame). Bad steps (zero, negative, NaN, infinite) are skipped. `show` draws a plate in the
  top left in the toast's look: cut corners, shadow, lined border with a gold inner line, gold numerals in Marcellus,
  a gold diamond, a muted "fps" label in Spectral, and the frame time in ms. The plate has a fixed width, so it does
  not change size as the numbers change.
- `crates/terrane_app/src/hud/mod.rs`: `pub mod fps;`.
- `crates/terrane_app/src/app/mod.rs`: `fps: FpsMeter` field on `App`.
- `crates/terrane_app/src/app/frame.rs`: each frame ticks the meter with the raw time between frames (the pacer's
  smoothed step still moves the camera). `fps_shown()` returns the setting in play, and in capture only for the
  `fps_*` presets. `capture_pose` sets `fps.capture_on`.
- `crates/terrane_app/src/app/chat_keys.rs`: the counter draws in the shared egui pass, after the toasts.
- `crates/orvale/src/settings.rs`: `show_fps` (default on), read and written as `show_fps` in the settings file, with a
  round-trip test.
- `crates/terrane_app/src/menu/options.rs`: "FPS counter" toggle at the bottom of Options > Interface.
- `crates/terrane_app/src/capture.rs`: `fps_counter` preset (the spawn view, with the counter on).
- `crates/terrane_core/tests/boundaries.rs`: `hud/fps.rs` added to `KNOWN_BREAKS`. See
  `memory/decisions/2026-12-04-fps-counter-known-break.md`.
- `docs/REFERENCE.md`: `fps_counter` in the preset list.

## Verified

- `cargo fmt --all -- --check`: clean.
- `cargo test --release -p terrane_core -p orvale`: all pass, including the boundary check.
- `cargo test --release -p terrane_app fps`: 6 unit tests pass (first reading, steady rate, settling, hitch, bad steps).
- `cargo build --release -p terrane_app`: builds with no warnings.
- Headless capture under xvfb with software Vulkan (lavapipe): `TERRANE_CAPTURE=preset:fps_counter` wrote
  `captures/fps_counter.png`. The plate is in the top left, the numerals and label are aligned, and the frame time
  stays inside the plate.

## Not verified

- The numbers. Software rendering gives about 5 fps (about 210 ms a frame) in the capture, so the reading means nothing
  there. It needs a look on the PC, with vsync on, in play.
- Windows and Mac builds: CI covers both, so this waits for the PR checks.
- The Options > Interface page: a new toggle row moves the page's layout. The `options_interface` reference frame
  will differ.
- Colours and type on the PC display. The plate uses the toast's look; Nate should judge it in play.
