# 2026-12-18 garden home portal

## Made (Nate, 18 Dec 03:07 UTC)
- Arrival 5 blocks ahead of the Garden's permanent home portal (ARRIVE_BACK 12 -> 5); scripts walk home from APPROACH_BACK 14 so the portal is shut at the start.
- The permanent home portal is gray (thinway::HOME_RIM/HOME_HEART), opens with its conjure animation within RETURN_NEAR, closes past RETURN_FAR, and turns to face the player every frame.
- The Hemwheel inside a dimension: Home is open (gray, note "the surface") and conjures a gray gateway that stages the main world at its spawn; the other Holds read "Go home first" and fizzle (thinway::open_in / note_in).
- Trips home use the same staging and predrain as the way in (#1620): the old world's chunks, coarse LODs included, all go at the swap (gpu.reset_world).
- dimension_stress.input: home by the wheel, then Holds stay shut inside the Garden.

## Verified (and how)
- orvale_game builds; thinway tests and the boundary guard pass.

## Not verified
- Not run. Needs the PC stress run and a look at the gray portal turning.
