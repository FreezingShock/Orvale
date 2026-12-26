# Export the sky as pictures (26 Dec 2026)

Nathan asked for the sky as panoramas, cube faces and numbers, to rebuild it in Roblox, with no change in the game.

## Made
- `--export-sky <folder>` (`docs/workflow/sky-export.md`): 8 named times and 8 halfway points, the sun and the moon as
  see-through pictures, a test set and `sky.json`. It calls the game's shader functions; only entry points are new.
- Two `sky_diag` bits in `atmosphere.wgsl` leave out the sun's disc and its tight glow. The game never sets them.

## Decided
- Named times: the pause menu's six, plus Dawn (6:15) and Dusk (17:30), the middle of the hours the clock calls that.
- Autumn day 13, clear, seed 7, no biome tint. Cloud cover is held at noon's for all times. High cloud quality.
- The tight glow of the sun and the whole glow of the moon go with the bodies, or the sky would show a second sun. The
  broad warm wash on the sun's side stays: it is the gradient.

## Verified (and how)
- The game's sky is unchanged: six captures (dawn, morning, noon, dusk, night, midnight) with the old and the new
  shader differ by 0.
- Against 64 game screenshots (16 hours, four headings, bloom and god rays off), with the sun, moon and live clouds in:
  mean difference under 0.1 of 255 by day and about 0.8 at night, where star edges differ.
- All 12 cube edges at each time: the step across an edge is no bigger than the step between neighbours inside a face.

## Not verified
- `cargo clippy` fails here on `terrane_core` code already on main (a new `chunks_exact` lint in this box's clippy).
- Not loaded into Roblox. Not run on a real GPU, Windows or a Mac.

## Next
- Cloud cover and the aurora jump at midnight in play (see Lessons). Worth its own PR.

## Lessons
- `docs/pitfalls/look-and-rendering.md`: compare skies over a meadow; the sky's clock counts the hour twice.
