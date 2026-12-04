# Spawn sets the body down on the ground

## Made
- `Collision::ground_under(feet)`: the top of the highest solid block under the body's footprint, from the feet's
  height down to y = 0. None while a chunk on the way is missing.
- `Player::place_on_ground(feet_y)`: stands the body without a fall.
- `App::spawn_settle`: true from start and seed change. `update_player` sets the body down on the ground once
  `ground_under` answers, and holds it still until then. A capture pose clears it.
- Tests: `ground_under` on a footprint over two columns, and the real seed-7 spawn: the fall ends where
  `ground_under` said it would.

## Verified
- `cargo test --release -p terrane_app`: 34 pass. Clippy shows nothing in the touched files.
- Capture under Xvfb: `preset:stand_plaza` and `preset:spawn` still render (captures are not affected by the settle).

## Not verified
- Not played. I did not run the normal start under a display to watch the drop-down happen, so the first-frame
  behaviour is untested.

## Next
- Play test on the PC.
