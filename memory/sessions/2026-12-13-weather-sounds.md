# 2026-12-13 Weather sounds

## Made
- `Spot::ThunderCrack` (`ambient_thunder_crack`): ragged bright crackle + broadband snap + falling thump, then a heavy roll.
  `Ambience::thunder_crack(near, pan, scene, out)` plays it; the weather calls it instead of `thunder` when near > 0.7.
- `Bed::Fog` (`ambient_fog`): damp low hush with rare faint drips. `WeatherScene::fog` (0..1) drives it (0.7 x fog,
  less under cover) and cuts bird rates by up to 70%. App passes `fog: 0.0` until the weather PR exposes fog banks.
- `Sound::Puddle` (`body_puddle`): a wet step (low slap, flat splash, lift suck, drops). Nate (13 Dec): puddle steps
  must sound watery, so with `Gait::puddle` EVERY step plays it at 1.2x, weight varied per step, and the dry ground step
  drops to 0.3 under it. A landing in a puddle splashes too. Deep water's wade wins.
  App passes `puddle: false` until a puddle query exists.
- `K_CREATURE` 184 to 188 (spots now run 172 to 183).

## Verified (and how)
- `cargo test --release -p orvale_core`: 1035 passed (new tests for fog, crack, puddle). App and game check clean.
- sound_preview: 244 sounds, 965 clips, 43.1 MB. Crack peak 0.73 vs far thunder 0.59; fog 0.09; puddle 0.14 vs wade 0.17.

## Not verified
- Not heard. WAVs in /mnt/project-files/sound-overhaul/weather/.

## Next
- Weather thread (PR 1232) wires `thunder_crack`, `fog` and the puddle flag.

## Wiring (after #1232 and #1235 merged)
- character.rs: `Gait.puddle = feet_in_puddle()`, `WeatherScene.fog = weather.fog()` (new getter), thunder near > 0.7
  plays `thunder_crack`. terrane_app tests 371 passed. Not heard in game.
