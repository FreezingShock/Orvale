# 2026-12-09 Toggle for the third canopy layer

## Made
- `TERRANE_INNER_DEPTH=2` goes back to two-cell inner leaf depth (default 3). Inner faces cut at 50 blocks, not 70. Reference and audit updated.

## Verified (and how)
- Core tests: depth 3 gives 108 inner quads on the 3x3x3 test block, depth 2 gives 54 (the old count). App tests pass.

## Not verified
- The GPU cost. The PC saw frame p99 2.12 ms to 4.26 ms over a range of merges that includes #702. Needs an A/B on the PC with the env var, with and without screenshots.

## Next
- Set the default from the A/B. If depth 3 is the cost, try limiting it to cells within a few blocks of the surface, or fewer inner faces beyond 30 blocks.
