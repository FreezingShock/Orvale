# 2026-12-12 Creature sounds

## Made
- `orvale_core::sound::creatures`: 13 sounds as `Sound::Creature(Creature)`, keys 178 to 190 (under `limit::KEYS` 192):
  sheep_call, sheep_hurt, sheep_death, shear, zombie_groan, zombie_hurt, zombie_death, skeleton_rattle, skeleton_hurt,
  skeleton_death, bow_shoot, arrow_hit, mob_burn. `Creature::named` looks one up by its catalogue name.
- Voiced calls: a fundamental that glides and quavers plus harmonics 1 to 7 weighted to a formant, with band-passed breath.
  Skeletons are bone clicks (crackle) and hollow knocks; the bow is a falling twang plus a whoosh.
- Asked for by the creatures thread (PR #1065), which wires the call sites in `terrane_app/src/app/frame.rs`.

## Verified (and how)
- `cargo test --release -p orvale_core`: 874 passed. fmt clean. terrane_app and orvale_game check clean.
- sound_preview: 205 sounds, 808 clips, 28.0 MB cache (was 23.9 MB), warm-up about 1.2 s on this machine, loudest peak 0.88.
  Creature peaks 0.15 to 0.6: above footsteps, at or below a stone break.

## Not verified
- Nobody has heard these. Listening files: /mnt/project-files/sound-overhaul/creatures/. Not run in the game (no call sites yet).

## Next
- Creatures thread wires the names. Tune by ear on the PC (bleat length and pitch, groan level).
