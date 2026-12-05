# Footstep sounds: surfaces, cadence, landings, and a voice limiter

## Made
- `crates/orvale/src/sound/`: the sound code moved here from `terrane_app`. `synth.rs` renders parts (tones, noise,
  grains) from a seed, with pitch, timbre, length and part-level variation. `mod.rs` holds `Sound` (place, break, step,
  land), `Surface` (grass, dirt, stone, wood, sand, snow, gravel), the block lookups (`placed`, `broke`, `stepped`,
  `landed`) and the clip recipes.
- `crates/orvale/src/sound/limit.rs`: the central voice limiter for every sound.
- `crates/orvale/src/sound/playback.rs`: rodio output, behind the `playback` feature. The game turns it on; the launcher
  does not.
- `crates/terrane_app/src/app/character.rs`: `walk_sounds` now uses stride by speed (2.0 walk to 2.6 sprint blocks),
  landing force from the fall speed, and silence while flying. `play_sound` and `sound_placed` ask for sounds.
  `frame.rs` calls `audio.tick()` every frame and asks for the break sound. `input.rs` asks for the place sound.
- Removed `terrane_app/src/audio/` and its `rodio` dependency (now behind orvale's feature).
- `crates/orvale/examples/sound_wavs.rs`: writes a WAV per surface (walk, soft and hard landing), place and break.
  Rendered to `/mnt/project-files/sounds-2026-12-04/` and zipped as `sounds-2026-12-04.zip`.
- `docs/game/GAME.md`: the Sound line no longer says the game has no sound.

## Verified (Linux, 4 cores, not the PC)
- `cargo test --release -p orvale` (and with `--features playback`): 169 pass. Includes 11 sound tests: every sound is
  bounded and finite; the same seed repeats and another differs; a footstep is quieter than a stone break on every
  surface; sprint is louder than walk; a hard landing is much louder than a soft one; surfaces come from their blocks;
  air is silent; the limiter test fires 500 requests in one frame and sweeps 4 seconds checking the voice, per-sound
  and cooldown bounds; a sweep of one block plays one break; a request that waits too long is dropped.
- `cargo test --release -p terrane_app`: 117 pass. `cargo test --release -p terrane_core`: 145 pass.
- `cargo test --release -p terrane_core --test boundaries`: pass (the engine files name no game).
- `cargo check --release -p orvale_launcher`: builds, and `cargo tree` shows no rodio in the launcher.
- `cargo fmt --all -- --check`: clean. Clippy on the new sound code and the touched app files: no warnings from them.
- Rendered WAVs: peaks are 0.10 to 0.17 for footsteps, 0.27 to 0.64 for breaks, and 0.84 to 0.96 for hard landings. None clip.

## Not verified
- Not heard. Nothing played through a device here. The WAV files are how to hear them; the game build is not run.
- Windows and macOS are not built here. CI's `app-windows` and `app-macos` check the compile on both; the rodio feature
  is the same crate as before, now enabled through orvale.
- The limiter's numbers (16 voices, 2 per sound, 0.15 s wait) are chosen by reading, not measured in play.
- Footstep loudness may be too quiet on laptop speakers; judge by ear.

## Next
- Nathan listens to the WAVs and the game, then says what to raise or lower.
- Steps on water and in shallow water (swimming) stay silent for now; a splash sound is not built.
