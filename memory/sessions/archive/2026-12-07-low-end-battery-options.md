# Session: low-end and battery options (7 Dec 2026)

## Made
- Settings: `frame_cap` (0 off, 1 = 30 FPS, 2 = 60 FPS) and `battery_saver` (bool) in `orvale_core/src/settings.rs`, saved and loaded like the other keys.
- `Settings::effective_frame_cap`, `effective_cloud_quality`, `effective_leaf_quality`: battery saver caps at 30 FPS, turns cloud quality off and caps leaves at Fast. The saved values stay as they were.
- Options > Graphics: "Frame cap" choice row and "Battery saver" toggle (row count 9 to 11).
- App: the frame cap waits with `ControlFlow::WaitUntil` in `about_to_wait` (not in headless capture or script runs). The sky, the leaf setting at startup and the leaf change path read the effective values.

## Verified (and how)
- `cargo test -p orvale_core --lib settings`: 12 passed, including the two new tests (battery saver values and round trip, frame cap clamp).
- `cargo test -p terrane_core`: 211 passed.
- `cargo check -p orvale_core -p orvale_game -p terrane_app`: compiles on Linux. Only existing warnings.

## Not verified
- No GPU in this container. Nothing was seen running, and no frame-time bench was taken before or after. The frame cap and battery saver are unmeasured.
- Options layout with the two new rows is not seen on screen.
- Windows and macOS builds not checked here; CI does that.

## Not done (from the request)
- Block art and block light as Options settings: both are env-driven (`TERRANE_BLOCK_ART`, `TERRANE_BLOCK_LIGHT`) and cached in statics, so making them live needs a remesh path. Left for a follow-up.
- Shadow, grass density and render distance presets, and auto battery-saver on battery power (macOS): not in this PR.
- Bench on the Mac via Remote Control: not started. The block-art audit owns that machine right now.

## Next
- Bench the frame cap (frame_stats `present_max` / frame log) on the Mac and PC, before and after.
- Expose block art as a setting; coordinate with "Audit block art performance" first.

## Update (same PR)
- Auto battery saver: `auto_battery_saver` (on by default on macOS). `power.rs` reads `pmset -g batt` at start and every 30 s; on battery the saver turns on by itself. Options > Graphics > "Saver on battery".
- The saver is now computed as `Settings::saver_on(on_battery)`; the effective_* helpers take that flag. The leaf setting remeshes when the saver changes.
- Still open: block art and block light as live settings (block art is a GPU value written once at upload, so it needs a buffer rewrite; block light needs a remesh; coordinated with the block-art audit thread), shadows, grass density, render distance presets, the Mac bench.
