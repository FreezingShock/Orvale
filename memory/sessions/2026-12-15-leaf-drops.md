# Session: leaf drops from the canopy (15 Dec 2026)

## Made
- Birds and sky-random leaves no longer spawn (ambient_life KINDS = fireflies, motes, butterflies).
- orvale_core::leaf_fall: sample (dense canopy, rate 6%, max 2 per call, 24 tries) and flake (size, fall, wind).
- Worker `Cmd::Fall` and `Msg::Drops`; app glue `leaf_fall()` in character.rs with its own 90-flake pool.
- Capture preset `leaf_fall` (seed 7, pose at the broadleaf edge west of the village).

## Verified (and how)
- `cargo test -p orvale_core --lib` passes (1123). `cargo test -p terrane_core --lib` passes (375). Boundary guard passes.
- `cargo check -p terrane_app -p orvale_game` gives the same 12 warnings as main.
- Sampler bench (`leaf_fall_bench`, release): 0.006 ms per call, worst case (canopy all round).
- Headless capture (lavapipe, Xvfb): flakes draw as small specks; `TERRANE_LEAF_FALL=off` capture differs.

## Not verified
- Look on a real GPU and whether the flakes read as leaves. At 1280x720 they are small specks.
- Frame cost in the live game on the PC (bench before/after not run; the worker lookups are about 24 + leafy neighbours).
- Birds' dead code is still in ambient_life.rs.

## Next
- PC A/B: TERRANE_LEAF_FALL on/off with frame log.
- Delete the unreachable bird and Kind::Leaf code paths.
- Real leaf silhouettes need a sprite path in the particle renderer (only cubes and streaks exist now).
