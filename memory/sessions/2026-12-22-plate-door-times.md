# Plate and door timing scripts (22 Dec 2026)

## Made
- Script command `watch x y z`: block changes and swing start and rest in a cell, in ms since `mark`.
- `plate_times.input` (no shots) and `plate_close.input` (slow-motion shots through the close).
- The plate lab has a wall past the doorway: `plate_walk` walked off the floating floor on a fast machine and was
  knocked out. Every plate script now ends on `expect health 100 100`.

## Verified
- `cargo test` (core, game rules, terrane_app). Lavapipe: all four plate scripts pass. The long walk without the wall
  left the lab floor and fell, so the knock-out was the fall.

## Not verified
- Real timings: lavapipe frames are about 300 ms, so swing start and rest land on one frame. The PC run gives them.
- Lavapipe shots taken just after the close show the door dark until a later frame (lower panel 61,42,42, then
  91,56,47). Cause not found; the PC shots will show whether it happens there.

## Next
- Queue `plate_times` and `plate_close` on the PC.

## Lessons
- A lab floor that floats needs a stop wall for any walk script (`docs/pitfalls/input-scripts.md`).
