# Ambient volume slider (12 Dec 2026)

## Made
- `Settings::ambient_volume` (key `ambient_volume`, default 80), `ambient_gain()` = master times Ambient, and
  `sound::Category::Ambient`. Options > Sound > Volume has an "Ambient volume" row.
- `ambient_sounds` in `app/character.rs` plays the ambience cues at the Ambient level instead of the World level.

## Verified (and how)
- `cargo test -p orvale_core` passes (911), including the gain test extended for Ambient. `cargo check` of
  `orvale_game` and `terrane_app` passes on Linux.

## Not verified
- The row was not seen in the menu, and nobody has heard the ambience yet.

## Next
- Nate listens (`ambient_demo.wav`, `/mnt/project-files/sound-ambience/`), then retune `ambient::LEVEL`, bird rates and
  the water and leaf thresholds. Rain and snow beds wait on a weather system.
