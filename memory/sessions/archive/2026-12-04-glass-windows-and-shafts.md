# 2026-12-04: glass windows in the village, build palette, shaft tuning

Thread: "Advance the rendering roadmap". Branch `claude/project-thread-jv4gna`. Same PR as the glass renderer (S5).

## Changed
- `terrane_core/src/village.rs`: a dark house's front and side windows are glass (`Block::Glass`); lit houses keep
  their lantern. No new randomness, so generation stays deterministic.
- `terrane_core/tests/village_windows.rs` (new): glass and lanterns both exist near spawn; the glass count is
  the same on repeated calls.
- `orvale/src/palette.rs` (new): slot 1 cobble, slot 2 glass, with a test. `orvale/src/lib.rs`: `pub mod palette`.
- `terrane_app/src/worker.rs`: `Cmd::Place` carries `block`, and `place_block` takes it. Tests pass the old cobble.
- `terrane_app/src/app/{mod,input,frame}.rs`: `build_slot` on the app, keys 1 and 2 set it (not in chat or menus),
  both place paths send `build_block()`.
- `terrane_app/src/capture.rs`: preset `village_windows` (camera at 8, ground+3, -14, looking north at the cottage).
- `terrane_app/src/water.wgsl`: shaft tuning after the PC capture: width 1.2 to 2.0, strength 0.32 to 0.85,
  brighter colour (0.78, 0.98, 0.93), and the fade runs over the last 20% of the length, not the last 45%.

## Verified
- `cargo test --release -p terrane_core`: all pass (117 unit tests and the integration tests, including the 2 new village tests).
- `cargo test --release -p terrane_app -p orvale`: all pass (62 app tests, 108 orvale tests, including the palette test).
- `cargo fmt --all -- --check`: clean.

## Not verified
- Not seen running. The glass windows, the preset framing and the shaft tuning need a PC capture.
- The dark slivers in `underwater_shafts-20261204T004808-23fa.png` are not explained. Shafts are additive and cannot
  darken, so they are probably terrain or leaves above the waterline showing through the surface from below. Not checked.
  Also not fixed: the top half of that view is outside the Snell window, so it is the flat "outside" colour.
  If the slivers persist after tuning, the next step is a capture with the shafts turned off.

## Next
- Connect the bag hotbar to the palette.
