# Creatures part 1: sheep with the full loop (12 Dec 2026)

## Made
- `terrane_core::entity`: creature bodies (box collision per axis, gravity, step up one block, swim, knockback, landing
  height for fall checks), `ray_box`, and a ledge `probe` (floor, wall, drop, water). 8 tests.
- `Rig::coarse()` (2x2x2 majority merge) for the far model; `actor::Frame::figure_tinted` for the hit flash.
- `terrane_app::crowd`: two-level models, culling behind the camera and past 96 blocks, blob shadows within 40,
  health bars (chamfered glass, red fill, cream rim, name and value) and damage numbers (gold on a crit).
- `orvale_core::creatures`: herds from 32-block seed cells, spawn/despawn ranges, caps, rest timer after losses, sheep
  AI (wander, graze, glance, flee and scatter the herd, follow wheat, return to the herd), hits, kills, shearing,
  regrowth, the sheep model in four fleeces plus shorn, and the damage formula (`damage.rs`).
- Shears item (iron, 2 iron bars), wool sources rewritten, bush wool removed. `/summon sheep [n]`.
- Glue: melee strike on the attack's hit frame, sword abilities hit creatures, mining paused while a creature is aimed,
  wool drops into the bag and the Collections, Combat XP on a kill.
- Captures `mob_sheep`, `mob_sheep_hurt`; script `sheep_loop.input`; bench `mobbench`; doc `docs/game/CREATURES.md`.

## Verified (and how)
- terrane_core, orvale_core and terrane_app tests pass (323, 885, 328). Boundary guard passes.
- Release game build (no default features) on Linux.
- Headless captures (Xvfb + lavapipe, seed 7): sheep row and hurt shot read well.
- `sheep_loop.input` headless: a wild herd stands on the Pine Forest floor near 10, 103; shears shear and the wool
  lands in the bag; Frostfall kills three sheep, they fall over and drop wool.
- `mobbench`: 48 sheep cost 6.0 µs a frame on 4 cores.

## Not verified
- Not seen on a real GPU or at real frame rates (walking, flee speed, knockback feel).
- No sounds of their own yet: hits use the wool block sounds, calls are silent (asked of the sound thread).
- Melee hits on a sheep only checked through tests and the ability path in the script, not with a live mouse click.

## Next
- PR 2: zombie and skeleton (see the decision file), damage to the player through Ward, Defense and Fall Guard.
- Lesson: `ground_under` from the sky lands on tree crowns; spawning reads from just above the generated surface.
