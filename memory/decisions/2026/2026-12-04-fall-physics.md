# Falls level off smoothly, wait for their chunks, and the camera eases height only on the ground

Status: Decided

**Decided** (4 Dec 2026, thread "Fix fast falling and fall speed cap", from Nathan's report that falling fast glitches
the character out and stops the fall too early).

- **Terminal fall speed is 60 blocks per second (was 55), approached smoothly.** Falling follows dv/dt = g (1 - v²/V²),
  where V is `MAX_FALL`. `terrane_core::player::gravity_step` takes the exact step, v' = V·tanh(atanh(v/V) + g·h/V). There
  is no hard clamp, so the fall never stops dead at a cap. Rising and standing still use the plain gravity as before.
- **A move too small to change the float still checks its cell.** `sweep` clamps the cell range so a sub-ulp move at a
  large coordinate (a resting body at y = 10 with a 1e-8 s remainder) cannot empty the range.
- **A frame waits for the chunks it can fall into.** `Collision::loaded(feet, reach)` checks the chunk at the feet and the
  one `reach` blocks below, where `reach` is `|vy| · dt + 1`. Unloaded chunks read as stone, so a fast fall used to land on
  the top of an unloaded chunk.
- **The camera eases its height only on the ground.** `Player::eases_height` is `!fly && on_ground`. In the air the body
  moves smoothly already, and the ease trails a fall by speed / 18 blocks, which passes the core's 3-block snap cutoff at
  about 54 blocks per second.

**Why:** the fall was capped hard, so it stopped speeding up abruptly. The glitch had three sources: the resting-body sweep
bug (a grounded body could read as airborne and show the falling pose), the chunk fallback at chunk edges, and the camera
snapping every frame near terminal speed.

**Applies to:** player physics (`crates/terrane_core/src/player.rs`) and its use in the app (`crates/terrane_app/src/player.rs`,
`app/frame.rs`). Noclip and spectator movement run in the fly path and are unchanged.
