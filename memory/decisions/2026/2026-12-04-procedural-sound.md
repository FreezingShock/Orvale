# Sound: procedural clips, one playback crate, in the app only

Status: Superseded in part by 2026-12-04-sound-in-game-crate (the pure sample functions)

**Decided** (4 Dec 2026, coordinator call for Nathan's block sound request).

**Why:** blocks need place, break, step and land sounds per material, with no asset files to license.

**Decisions**

- Clips are made in code (`terrane_app/src/audio/synth.rs`): each material is a few sine tones and filtered noise bursts,
  with a random pitch of up to 8% either way per sound. Materials: stone, wood, earth, sand, leaf and plant, glass, metal,
  water. Kinds: place, break, step, land.
- One playback crate, `rodio` 0.23 with `default-features = false, features = ["playback"]`, in `terrane_app` only. No
  decoders are pulled in, since nothing is loaded from files. Its licence is MIT OR Apache-2.0; `cpal` (Apache-2.0)
  sits under it. The other new crates in the lock are permissively licensed (MIT, Apache-2.0, BSD-2-Clause).
- `terrane_core` gets no audio code and no new dependency.
- No output device (headless capture, CI, no sound card) gives a silent `Audio`, with one line on stderr.
- Volume: the existing master and effects sliders in Options. World sounds use master times effects. Music has no
  sound yet, so its slider stays a placeholder.
- The sounds are picked from the block's `Material` in the registry (`terrane_core::registry`), so a new block gets
  its sound from its material, with no change to the audio code.

**Not decided:** music, and a sound per block beyond its material.

**Applies to:** every block that is added. Its `material` chooses its sound.
