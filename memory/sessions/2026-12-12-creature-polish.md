# Creature polish: flinch, stagger, deaths, bow tell (12 Dec 2026)

## Made
- Poses (`look.rs`, `humanoid.rs`): flinch laid over every kind, death fall curve (`look::fall`) with a settle, zombie
  shamble (dragging leg, hunt lean, body throw on the blow, arms flung up on death), skeleton bow kick and a loose
  collapse, sheep chew-and-tug while grazing and a bounding flee.
- `Creature::stagger` (zombie 0.26 s, skeleton 0.34 s): no thinking or walking, loose grip so the knockback reads.
- Particles on `terrane_core::particles`: `fx::hit_chips` (coloured chips, crit sparks, bigger on a kill),
  `fx::nock_glint` (bow glint 0.35 s before a shot), `fx::arrow_trail`. New events `Nock` and `Trail`; `Struck` carries
  `crit` and the chip colour.
- Capture preset `mob_poses` (and `Creatures::pose_motion_for_capture`). Tests: stagger, fall curve, flinch, nock before
  shot and trail.
- `docs/game/CREATURES.md` has a Feel section. Balance numbers, speeds, arrow lead and spread untouched.

## Verified (and how)
- `cargo test --release -p orvale_core`: 915 pass. Release game build on Linux.
- Headless captures (lavapipe, seed 7): `mob_poses`, `mob_fight`, `mob_sheep_hurt` in /mnt/project-files/creature-polish/.
  Poses read: bounding sheep, flinching zombie, bow kick, both hostiles and a sheep mid-fall.
- `mobbench` before/after (4 cores): night fight 3.7-4.0 us -> 5.4-5.5 us a frame, 12 sheep 1.9 -> 2.8-3.0 us. Microseconds, but
  the pose maths costs a little more.

## Not verified
- Nothing seen moving: the flinch, stagger and bow kick are short animations; headless shots only show frozen poses.
  Needs a GPU/live feel check (knockback with stagger, the glint timing, whether the arrow trail is too faint or too loud).
- Chip and glint particles are not in a capture (the capture world is frozen). Not seen on a real GPU.
- Sheep graze tug timing is time based and was not captured.

## Next
- Nate's read of the feel; then the balance pass (HP, damage). Possible: sound for the nock, dodge-roll window check.
