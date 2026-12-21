# Tall plants toggle check (14 Dec 2026)

## Found
- `TERRANE_TALL_PLANTS=off` works: tall_pine headless captures, default vs off, differ in 131,784 pixels (more than 8 levels), so the plants change. The PC runs showing no difference probably did not pass the variable to the game (or the cache hid it; the mesher reads it live). Now the game prints one line, `TERRANE_TALL_PLANTS=off: no double-tall plants`, to stderr when it reads off, so a log shows it.
- The F3 triangle counter does not include props, so "tris the same in all four" proves nothing about the toggle.
- PC numbers on 8b443b84 (props 1.127 vs 1.134 ms, meadow): double plants cost nothing measurable now. The earlier +0.3 ms was probably noise or went away with the half-detail step.
- Props draw once, in the main pass (`render/draw.rs`), never in the shadow pass; the cherry bushes are model blocks drawn only by the prop layer. So the +0.75 ms total outside the props pass at 25 blocks back (cherry off to on) has no mechanism I can find in code; likely run noise (meadow props runs spread 1.21 to 1.55).

## Next
- Repeat the cherry A/B 5 times interleaved with the per-pass GPU split, same preset, and check which pass moves.
