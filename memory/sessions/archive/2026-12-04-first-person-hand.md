# First-person hand

## Made
- `terrane_app/src/app/hand.rs` (new): `Hand`, the dwarf's right arm (`ARM_R` part of `orvale::character::dwarf`) drawn
  from the eye. Walk bob from the stride phase and ground speed, idle sway, and a swing: `strike()` on a break or
  place, `update(..., digging, ...)` keeps it going while a block is being broken. `pin()` fixes the swing for captures.
  The held-item hook is `build` (the hotbar, #118, will pass the item's model there). Nothing is drawn there yet.
- `actor.rs` (engine, generic): `Frame.hand` list, `Frame::view_part` (parts of one joint, placed by a matrix, normals
  through the inverse transpose), `Renderer::has_hand` and `draw_hand`, and `Model::pivot` and `Model::unit`.
- `render/draw.rs`: one pass after the water and the HUD shapes, depth cleared, bind groups 0 and 1 as the figures use.
- `app/character.rs`: `first_person_hand` shows the hand in the First view once the blend is at least 0.7 and the menu
  is closed. In capture it shows only for `hand_` presets. `movement_effects` updates the hand; digging = `mining` is set.
- `app/input.rs`: `break_aimed` (after the mode check) and `on_place` call `strike`.
- `app/frame.rs`: a capture pose sets the First view for `hand_` presets and the Behind view for every other pose.
- `capture.rs`: presets `hand_idle` and `hand_swing` (seed 7, the plaza, eye height, pitch -0.3). `hand_swing` pins the
  swing at 0.45.
- Decision: `memory/decisions/2026/2026-12-04-first-person-hand-remap.md`.

## Verified
- `cargo test --release -p terrane_core -p terrane_app`: all pass (71 core, 122 app). Five new tests in `app::hand`:
  the fist is low and right of centre; the remapped narrow view projects where the hand's own narrow projection puts it
  (to 1e-3); only the arm's colours are used; a strike swings and returns to rest; digging keeps swinging.
- `cargo fmt --all -- --check` clean. `cargo build --release -p terrane_app` builds.
- Capture on Linux under `xvfb-run` with lavapipe (software Vulkan, not the PC's RTX 3060 Ti): `hand_idle` and
  `hand_swing` render, the hand is lit and fogged like the world, and the swing drops the fist toward the aim.

## Not verified
- Not played. The swing on a real break or place, the timed-dig loop, and the walk bob are untested. Captures stand
  still, so the bob is zero there.
- Not run on the PC's GPU. Windows and macOS builds are checked by CI only.
- The fist is small: the dwarf's arm is a 2.5-voxel sleeve and a 1-voxel fist, so from the eye it reads mostly as a
  sleeve. A longer hand or forearm would be a change to the character model (the character thread's file).
- The hand fades in at blend 0.7 rather than easing, so it pops in on the change into first person.
- The held item is a hook only (the doc on `build`); no item is drawn.

## Next
- Look at `hand_idle` and `hand_swing` on the PC. Tune `SHOULDER`, the reach and `HAND_FOV_DEG` in `app/hand.rs`.
- Decide on a longer fist for the first-person arm (character model), if the sleeve-heavy look reads wrong.
