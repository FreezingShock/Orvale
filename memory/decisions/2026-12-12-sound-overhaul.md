# Sound overhaul: realistic footsteps, block matter, softer interface

Status: accepted (Nate asked for a complete sound overhaul, 12 Dec 2026). Supersedes the surface list and levels in
`2026/2026-12-04-sound-in-game-crate.md`; its limiter rules stand with the numbers below.

- Sounds stay procedural (no files). New synth parts: `Band` (band-passed noise with a rise), `Thump` (pitch-drop weight),
  `Crackle` (band-passed grains). The old `Noise`, `Grains` and `Chirp` parts are gone. Pure tones only where real
  things ring (metal, glass, ore glint, bells for rare rewards). This removes the ringing sine under every stone and
  wood step, the main cause of the "static, beepy" feel.
- Footsteps are heel, surface texture, toe (50 to 80 ms later). Eleven surfaces (adds leaves, metal, glass, cloth). A
  per-surface trim keeps them within 2.5x of each other in peak level (a test checks it).
- Block sounds use `Matter` (14 kinds, adds ore, turf, gravel, snow, cloth) for place, mining hit and break. Mining
  strikes have their own short knock (`Sound::Hit`) at 0.6 of the World level, instead of the place sound at 0.33.
- When feet fall moved to a pure state machine, `sound::steps::Footsteps`: cadence by speed (2.1/2.8/1.5 steps a second
  for walk/sprint/crouch) instead of every 2 to 2.6 blocks; first step at once, scuff on stopping, step up/down a
  block, feet alternate left/right (pan 0.14), layers for plants (`Brush`), water (`Wade`) and armour (`Jingle`), a
  push-off on jump, a whoosh on a mid-air jump, a scrape on slides.
- Wool, beds and carpet get the cloth surface and matter by name, so the bed thread needs no sound code.
- Playback is stereo; the cache keeps 16-bit clips, 4 variants, and never repeats the last variant of a sound.
- Limits: 24 voices (was 16), keys up to 176 (room for new interface events), cooldowns for the new kinds.
- Levels: steps a little under the old ones at a walk (about -3 dB), crouch clearly quieter, sprint about equal;
  breaks, places and interface sounds slightly quieter and shorter. Not tuned by ear yet.
- The block under the feet comes from the world thread (`Cmd::Feet` / `Msg::Feet`), not the collision bits, which
  cannot tell grass from stone. The collision answer is the fallback until the world replies.
