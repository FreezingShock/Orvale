# 2026-12-07: launcher panoramas baked from the game

## Made
- `crates/orvale_launcher/src/panorama.rs`: bakes five capture presets (plaza, far_view, ring_water, leaves_close,
  shore_band) at 1320x900 by running the game with `TERRANE_CAPTURE`, into `target/panoramas/<major>.<minor>/`.
  A set is baked only when the current milestone (`orvale_core` release) has none, so normal pulls cost nothing.
  A failed or timed-out bake (15 min) keeps the last good set. Older sets are deleted after a new one completes.
- `main.rs`: the carousel shows the newest complete set, else the PNGs built into the launcher. A bake that finishes
  swaps the set in on the next frame. `orvale_launcher --refresh-panoramas` bakes on demand and exits.
- `process.rs`: `Event::Panoramas`.

## Verified
- `cargo build --release -p orvale_launcher -p orvale_game --locked` (Linux): builds. Unit tests in `panorama.rs` pass
  (`cargo test -p orvale_launcher --locked`).
- Real bake under Xvfb with Mesa lavapipe: `--refresh-panoramas` wrote five 1320x900 PNGs in 6 min 15 s (4-core cloud box).
  Earlier, three 1280x720 shots from the game took 2 min 40 s on the same box (load included).
- Launcher starts under Xvfb with the baked set present and does not crash (20 s smoke run).

## Not verified
- The pictures were not looked at closely in the carousel. The launcher was not screenshotted.
- PC GPU timing and picture look. Lavapipe is a software renderer and misses GPU-only issues.
- Mac: the bake path uses `terrane_app` without the `.exe` suffix. Not built or run on Mac.
- Storage is per machine (`target/`). Release-asset publishing is not built.

## Next
- Time one bake on the PC (RTX 3060 Ti) with `--refresh-panoramas`, and report the number.
- Look at the five pictures in the carousel on the PC, then decide the set of views.
- A later step can publish a set as a release asset so Mac does not bake its own.
