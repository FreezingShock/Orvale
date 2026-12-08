# Sound lives in the game crate, with one voice limiter for every sound

Status: Decided

**Decided** (4 Dec 2026, Nathan's footstep request and his follow-up on sound spam).

**Why:** the sound code sat in `terrane_app` with the rodio playback, and it named no game words, but its clips and
its material mapping are game feel. Nathan also asked that no sound can stack up and play all at once, in any part of
the game. The boundaries test (`terrane_core/tests/boundaries.rs`) rejects a new engine file that names the game, so
the playback could not stay in `terrane_app` once it used the game's sound types.

**Decisions**

- The clips, surfaces and the sound each action makes are in `crates/orvale/src/sound/` (`mod.rs`, `synth.rs`). They
  are pure: they return samples and touch no device. This supersedes the parts of `2026-12-04-procedural-sound.md`
  that put `synth.rs` and the rodio playback in `terrane_app`.
- Surfaces for footsteps and landings are grass, dirt, stone, wood, sand, snow and gravel. Each block gets its surface
  from its name, or from its material when it has no name of its own (`sound::surface_of`). Water gives no step sound.
  Place and break still use the block's material.
- The rodio playback is `orvale::sound::playback`, real only with orvale's `playback` feature. Without it `Audio` is a
  silent stub, so orvale and the launcher never build rodio. `terrane_app` has a default-on `audio` feature that turns
  `playback` on. A headless build (capture, a CI container without ALSA) uses `--no-default-features`: its tree has no
  alsa-sys, rodio or cpal (checked). The coordinator asked for this after the Linux containers failed to build.
- The voice limiter (`orvale::sound::limit`) is the only place that decides whether a sound plays. Its limits: a
  cooldown per sound (break and place 0.03 s, step 0.09 s, landing 0.12 s), at most 2 of one sound at once, at most 16
  sounds at once, and a queue of 24 waiting requests whose entries are dropped after 0.15 s.
- The limits are audio only. Mining, placing, breaking and landing always happen whether or not their sound plays.
- A footstep is 0.4 of a level at most, under a break's 1.0, and a sprint is louder than a walk. The stride is 2.0
  blocks at a walk and 2.6 at a sprint, so the feet come about 2.3 times a second at a walk and 2.7 at a sprint.
- Steps are silent in the air, while flying (Creative fly and Spectator), and in capture runs.
- A landing's force comes from the fall speed: full force at 30 blocks a second.

**Not decided:** the levels by ear (footsteps peak near 0.1 to 0.17 in the rendered files, breaks near 0.3 to 0.6, so
steps may need raising); a sound per block beyond its surface; music.

**Applies to:** every sound the game makes. A new sound is one more `Sound` variant with its key and cooldown in
`sound/mod.rs` and `sound/limit.rs`.
