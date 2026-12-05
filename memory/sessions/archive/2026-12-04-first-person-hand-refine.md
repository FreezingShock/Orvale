# First-person hand: refinement

## Made
- `app/hand.rs`: the first-person hand now draws from its own view copy of the dwarf's arm (`view_arm`), with a chunkier
  fist. The fist is the arm's lowest layer, widened by one voxel each side in x and z and given a layer one voxel down.
  `orvale::character::dwarf` is unchanged, so the third-person model is the same.
- `VIEW_SCALE` (1.2) sizes only the first-person hand.
- A raise: when the view becomes first person (`view == First` and blend at least 0.7) the hand starts low and rises
  over `RAISE_SECONDS` (0.32). `settle()` puts it up for captures.
- The walk bob softens at a sprint: `SPRINT_CALM` 0.4 leaves 40% of the bob at `SPRINT_SPEED`.
- `character.rs`: `movement_effects` passes the first-person state to `update`; `first_person_hand` builds from the
  character's kind and settles the raise for `hand_` captures.
- `docs/REFERENCE.md`: lists the `hand_idle` and `hand_swing` presets.

## Verified
- `cargo test --release -p terrane_app hand`: 8 pass. New: the view fist has more voxels than the third-person fist, and
  the third-person fist is still 9 voxels; the raise runs from low to up and restarts on a fresh switch; a sprint gives
  less than 60% of the walking bob.
- `cargo build --release -p terrane_app` builds.
- Captures on Linux under `xvfb-run` with lavapipe (software Vulkan): `hand_idle` and `hand_swing` re-rendered. The fist
  reads clearly as a skin tip in both.

## Not verified
- Not played. The raise on a real switch, the sprint bob, and the swing on a real break are untested in motion.
- Not run on the PC's GPU; CI checks Windows and macOS builds only.
- At 1.2 the hand is large in the lower centre, especially in the swing. If it covers too much of the view on the PC,
  lower `VIEW_SCALE` (1.1 would still show the chunkier fist).

## Next
- Nate's play test. Tune `VIEW_SCALE`, `SHOULDER`, `RAISE_SECONDS` and `SPRINT_CALM` in `app/hand.rs` from his feedback.
