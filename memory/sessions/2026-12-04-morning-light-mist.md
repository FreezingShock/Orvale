# 2026-12-04: morning mist and identical noon captures

## What changed
- `crates/terrane_app/src/capture.rs`: `noon_village` no longer uses the fixed sea sun. Its `+h=` hour now moves the
  sun, so 7:00 and 8:30 stop rendering the same. The fixed sun had hidden the hour override.
- `crates/terrane_app/src/atmosphere.wgsl`:
  - Valley mist is cut back. It now only reaches low ground (world y from sea level + 4 to + 14) and only beyond
    50 to 160 blocks. Strength drops from 0.6 to 0.14, so far views keep their colour at 7:00 and 8:30.
  - Morning and evening gold: sun mix 0.7 to 0.5, sky ambient mix 0.5 to 0.3.

## Verified
- `cargo fmt --all -- --check`: pass.
- `cargo test -p terrane_core`: pass.
- `cargo test -p terrane_app`: 101 passed, 2 ignored.
- Headless captures on lavapipe (xvfb-run), no panics: `noon_village+h=7.0`, `noon_village+h=8.5` (now
  distinct), `far_view+h=7.0`, `far_view+h=8.5`, `far_view+h=12.0`. The 8:30 far view was checked by eye:
  colour holds in the mid-distance forest and fields, and haze sits on the horizon band and low valleys.

## Not verified
- PC GPU captures for `noon_village+h=7.0/8.5`, `far_view+h=7.0/8.5` and the aerial spawn view. Lavapipe can miss
  GPU-only differences, so the PC needs to recapture.
- The morning sun curve is still too high at 7:00 (about 0.37 elevation, target about 0.15). The sky thread owns it.
- The dusk sun-to-moon switch in `app/sky.rs` `uniforms()` still jumps about 163 degrees near day 27.8. Sky thread.
