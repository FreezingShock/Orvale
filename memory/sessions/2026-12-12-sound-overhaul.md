# Sound overhaul, part 1: footsteps, blocks, interface (12 Dec 2026)

## Made
- `sound/synth.rs`: `Band`, `Thump`, `Crackle` parts (state-variable filter, level-normalised bands), soft limiter,
  tails cut 40 dB under the peak, 8 ms end fade, parts stop at their own tail (faster render).
- `sound/voices.rs` (new): footstep recipes for 11 surfaces, landings, slides, brush, wade, jingle, whoosh; block
  recipes for 14 matters in three touches (place, hit, break).
- `sound/steps.rs` (new): `Footsteps`/`Gait`/`Cue`, the pure footstep logic, with 6 tests.
- `sound/mod.rs`: `Surface` and `Matter`, name-based mapping (slab/stair suffixes stripped), new `Sound` kinds and
  keys, `hit`, `matter_of`, `brushes`, `is_water`; 13 tests (level band, loudness order, mapping).
- `sound/ui.rs`: frequent sounds are taps and rustles; rare ones small bells.
- `sound/playback.rs`: stereo `play_panned`, no-repeat variant pick, 16-bit clip cache (`cache.rs`).
- App: `walk_sounds` feeds `Footsteps` (armour count, block at the feet); `hit_tick` plays `sound::hit`.
- Bug fixed: on main every footstep on a full block played stone. `ground_block` reads the collision bits, which hold
  only solid, water and air (and real ids just for slabs, stairs and fences). The world thread now answers a per-frame
  `Cmd::Feet` with `Msg::Feet(ground, at_feet)` when either changes; plants at the feet were invisible for the same
  reason.
- `examples/sound_preview.rs`: every clip as WAV plus a scripted stereo `walk_demo.wav`, with stats.
- References for behaviour only (no assets): Presence Footsteps (material-based steps per block), Dynamic Surroundings
  (armour foley, layered surroundings), Sound Physics Remastered and AmbientSounds (for part 2).

## Verified (and how)
- `cargo test --release -p orvale_core -p terrane_core -p terrane_app`, `cargo fmt --check`, clippy on orvale_core (no
  new warnings in sound/), `cargo check -p terrane_app`.
- `sound_preview`: 168 sounds, 672 clips, cache 19.2 MB (main: 97 sounds, 291 clips, 33.6 MB), full warm-up about
  0.85 s on a background thread (main: 0.37 s). Peaks all under 0.9.
- Spectrograms before/after (/mnt/project-files/sound-overhaul/): the 210 to 340 Hz sine ring under stone and wood
  steps is gone; heel and toe show as two contacts; breaks are an impact then 200 ms of debris.

## Not verified
- Nothing has been heard by anyone. Levels and character are judged by tests and spectrograms only.
- Not run in the game on any machine. Step-up detection depends on feet height changing while `on_ground` stays true
  over two frames; if the body leaves the ground for a frame on a stair, the step comes from the landing instead.
- Warm-up takes longer; a sound played before warm-up ends renders on the game thread (about 1.3 ms per clip).

## Next
- Part 2: ambience beds (wind by height and exposure, birds by day, crickets at night, water near shores, leaf rustle
  near trees, enclosure damping) per docs/plans/world-immersion.md A1.
- Listen on the PC and tune `STEP_LEVEL`, `step_trim` and the break/place gains by ear.
- Add the events the sword, block-menu, bed and enchant threads ask for.
