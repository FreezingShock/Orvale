# Procedural block sounds (stage 4a of the block plan)

## Made
- `terrane_app/src/audio/synth.rs`: clips made in code per material (stone, wood, earth, sand, leaf, plant, glass,
  metal, water) and kind (place, break, step, land), with a random pitch per sound. Pure: returns samples.
- `terrane_app/src/audio/mod.rs`: `Audio` opens the default output with rodio 0.23 (`playback` feature only). No device:
  silent, one stderr line. `play(material, kind, gain)`.
- Wiring: a break plays when the break completes (`Msg::Broke`, in `app/frame.rs`); a place plays on click
  (`app/input.rs`); a footstep every 2.2 blocks walked on the ground, and a landing, sound the block under the feet
  (`app/character.rs`, `walk_sounds`). Nothing plays in a capture run.
- Level: `orvale::settings::Settings::effects_gain` (master times effects), with a test. The Options sound note now
  says the levels set block sounds, and music is not in the game.
- `Cargo.toml`: `rodio = { version = "0.23", default-features = false, features = ["playback"] }`. Lock adds cpal 0.18.2,
  alsa, coreaudio-rs and the windows-* crates. wgpu stays at 24.0.5.

## Verified (Linux, 4 cores, not the PC)
- `cargo test --release -p terrane_app`: 119 pass (3 new synth tests: every material and kind is bounded and finite; a seed
  repeats; a break is louder than a step; glass rings longer than earth).
- `cargo test --release -p orvale --lib settings`: 8 pass, with the new gain test.
- `cargo test --release -p terrane_core --test boundaries`: pass (the audio module names no game).
- `cargo build --release -p terrane_app`: builds. Linux needed `libasound2-dev` (installed here for the build).
- Licences checked with `cargo info`: rodio MIT OR Apache-2.0, cpal Apache-2.0, alsa Apache-2.0/MIT, alsa-sys MIT,
  coreaudio-rs MIT/Apache-2.0, dasp_sample MIT/Apache-2.0, mach2 BSD-2/MIT/Apache, windows MIT/Apache-2.0, objc2-core-audio
  Zlib/Apache/MIT, num-bigint MIT/Apache.

## Not verified
- Not heard. The sounds were not played through a device here; the synth tests check bounds and shape, not how they sound.
  The PC (or a Mac) must listen before they are called good.
- Windows and macOS are not built here. CI's `app-windows` and `app-macos` are the check. Building `terrane_app` on
  Linux needs `libasound2-dev`; CI builds the app only on Windows and macOS.
- Footstep timing and the landing sound are from reading the code; not seen in the game.
- The volume slider's effect is not heard.

## Next
- Break particles in the block colour (the last item of stage 4).
- Shapes (stage 2) and items (stage 3) as planned; multi-block structures are in stage 5 of the decision.
