# Session: sound overhaul and UI sounds (7 Dec 2026)

## Made
- Clip cache (`sound/cache.rs`): 3 variants per sound, 4 loudness buckets for footsteps and landings, shared clips,
  background warm-up behind `sound_prewarm`.
- Per-play variation: a random clip variant, pitch up to 4% either way (rodio playback speed), level up to 8% down.
- UI sound set (`sound/ui.rs`, 13 sounds) built on new `Chirp` and `Ping` synth parts. Event table in
  `sound/events.rs`.
- Wired now: pack open and close, Hearthbook page turn (on book change), hotbar switch, slot click in the Pack,
  item pickup, item drop, chat open, command ok and error, level up (in the skill-button line).
- Settings: `ui_volume` (UI slider) and `sound_prewarm`. Options: World and UI rows.
- `examples/sound_bench.rs` (run with `cargo run --release -p orvale_core --example sound_bench`).
- Doc: docs/kb/game/character-and-sound.md updated for the new files.

## Verified (and how)
- `tools/quiet.sh` on Linux, with ALSA headers installed: `cargo fmt --check`, `cargo test --release -p terrane_core`
  (180 passed), `cargo test --release -p orvale_core` (390 passed), `cargo test --release -p terrane_app` (189 passed),
  `cargo check -p terrane_app --no-default-features`, and the CI command `cargo check --release -p orvale_game
  -p orvale_launcher --locked`.
- Bench (sound_bench, release, Linux container): 94 sounds, 282 clips. Play with no cache: about 0.7 ms per sound on
  average. Warm-up of all clips: about 210 ms on a background thread. Play with cache: about 0.03 µs.

## Not verified
- Nothing has been heard. No audio device here. The sounds are judged by the code's tests, not by ear.
- Game load time is not benched. No display or GPU in this container. The only change on the start path is a thread
  spawn in `Audio::open` when prewarm is on.
- Not wired: button hover (no hover event exists in the button line yet), menu open and close for the title and pause
  menus, collection tier (`Event::CollectionTier` exists, nothing raises it yet), page turns other than the Hearthbook.
- Command ok plays after `run_action` even if that action logged its own error.
- Level-up clip is about 2.4 s long (the length rule uses 6 decay times, which is conservative).
- Music is not touched.

## Next
- Wire hover and the title and pause menus (needs a hover-state change in the button line and the menu code).
- Listen on the PC and Mac; tune gains by ear. Check the level-up and tier clips' length.
- Decide whether tier-ups should raise an event from the collection code.
