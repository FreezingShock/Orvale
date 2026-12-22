# Scripted checks for the Combat, Fishing and Farming perks

## Made
- `docs/workflow/input-scripts/perks_farming.input`, `perks_fishing.input`, `perks_combat.input` (guard, parry, return)
  and `perks_combat_strikes.input` (cleave, shockwave). Each tries a perk below its level first.
- New script steps: `expect line`, `wait_line`, `wait_game`, `wait_blow`, `expect blow`, `expect parried`,
  `expect stunned`, `expect wounded`, `expect have`.
- Fix: Grapple Line now sweeps the whole frame's flight, so a slow frame cannot carry the bobber past a drop.

## Verified
- `cargo test --release` for terrane_core, orvale_core and terrane_app.
- The four scripts pass headless (Linux, software rendering, seed 7): Farming 22 of 22, Fishing 11 of 11, sword
  strikes 12 of 12, guard 8 of 8.

## Not verified
- No run on a real GPU. How the perks feel.

## Traps for script writers
- Game time runs slower than real time on a slow machine: time game rules with `wait_game`.
- `/tp` into terrain can land the player back at spawn; `stand` on known ground.
- A click while still falling is the air slam, not the combo.
- Mining materials such as gem dust go to the sacks: use `expect have`, not `count`.

## Next
- Queue the four scripts on the PC.

## Lessons
- Two lines added to `docs/pitfalls/input-scripts.md`: game time against wall time, and `/tp` into terrain.
