# Pressure plate and door audit (21 Dec 2026)

## Made
- An open door no longer stops a body walking down the middle of the doorway: the walking collider is 2/16 thick
  (`doors::collider`), the drawing is unchanged at 4/16.
- A plate only swings a door that stands shut. A door's shape cannot say open or shut, so `plates::way_is_z` reads the
  frame (walls or the other leaf), then the plate's side. Before, stepping on a plate shut a hand-opened door in your face,
  and villagers with a house plate had their door toggled back.
- A second plate at a double door's other leaf shares the open door instead of shutting it.
- A plate saved while pressed takes its open door back on the next step; quitting lets go of all plates first.
- A door turned back and forth mid-swing ends at a rest pose (`app/swings.rs`).
- The mesh returns at the end of a swing, not 60 ms early (the door was drawn twice at two angles).
- Input script `plate_walk.input`: walk through a plated doorway.
- Hold times unchanged: 1 s after stepping off, gold 4 s (the earlier decision).

## Verified
- `cargo test`: plate tests on a real `World` with a walking `Player` (the walk test failed before the collider fix), and
  the swing test.
- Lavapipe, seed 7 plate lab: `plate_walk.input` and `plate_step.input` pass (with a 12 s first wait on a slow box).

## Not verified
- GPU check on the PC: pending. Villager walking through a plated house door was reasoned from code, not watched.
- Sound was not heard.

## Next
- A door drawn by a closing swing, at rest, is darker than the standing door (lab door, lower panel 68,47,44 against
  90,56,46 on lavapipe), so it brightens when the mesh takes over. Open pose matches. The sun-shadow sample in
  `actor.wgsl` (`PROP` branch) against `fine.wgsl` `prop_shadow` is the lead; not proven.
