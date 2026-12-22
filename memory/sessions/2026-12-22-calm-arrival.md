# 2026-12-22 a calm arrival, and the gentle freeing out again

## Found (PC, dimension_stress.input, portal_pc_R1a to R4b; two runs each, 2 to 4 GB of memory free, so noisy)
| Run | Frames over 50 ms | Settle median / max ms |
| --- | --- | --- |
| R1 default (old world freed slowly, #1905) | 11, 12 | 1764 / 3649, 1392 / 3182 |
| R2 old world freed at once | 5, 10 | 1818 / 3448, 1629 / 3519 |
| R4 `TERRANE_PLAY_THREADS=2` | 2, 3 | 2284 / 5913, 2626 / 6621 |

- Freeing the old world is not the cause. The threads that build chunks are.
- In G1 and G2 no slow frame came while the portal was open and the Garden was being built behind it (the waiting
  messages may have paused that build). They came after the walk-in, with about 2,700 messages waiting.

## Made
- `mesher::calm`: 2 threads for the first 1.5 s after a portal arrival, then 5. `TERRANE_CALM_MS=0` is the old way.
- The slow frame line in the chunk log says how long after an arrival it came and how many messages were waiting.
- #1905's code is out (`retire.rs`, `World::close`): it removed no slow frames. Held chunks finished in about 11 ms
  instead of 33, but the swirl covers both.

## Verified
- terrane_core and terrane_app tests, clippy on terrane_core; `portal_home.input` passes on the cloud box.

## Not verified
- That it helps on the PC: default against `TERRANE_CALM_MS=0`, two runs each, is asked for.

## Next
- If the calm moment does not get near 2 or 3 frames with the default's settle, take it out, keep 5 threads and write
  the limit down.

## Lessons
- none: the PC run decides whether there is a rule to write.
