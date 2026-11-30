# 2026-11-30: far water hidden at coarse levels (thread "Keep far water from vanishing")

## Made
- `crates/terrane_core/src/gen.rs` `columns()`: at levels 2 and up, a column near the sea line (3x3 window
  within 12 blocks of SEA) now takes the lowest fine ground inside its own cell, not the window's centre
  heights. The scan stops at the first fine column under SEA, since that already makes the cell water.
  Far from the sea the window is unchanged.
- `crates/terrane_core/tests/coarse_water.rs`: new test. Seeds 7 and 2, levels 1 to 4, a 512 block area on the
  coast. Fails on the old code at seed 7 level 3, passes now.
- `PITFALLS.md`: one entry on the window.

## Verified
- `cargo test --release -p terrane_core`: all pass, including the new test.
- Scratch probe (deleted, not committed): on seeds 2, 7, 8, 11, 21, 2026 the old `low` hid fine water in 7 level-4
  columns on seed 7 (and 1 at level 3). With the fix, 0 hidden on all six seeds, levels 1 to 4.
- Every water column at levels 0 to 4 on seed 7 already had its +y water quad, so the mesher and the draw path
  were not dropping water. The gap was in generation.
- Bench (`bench -- 7`, this container, 2744 chunks, `mesh_seams`): 9.0 s before. Full exact scan 17.9 s (+99%).
  Sparse only 10.6 s (+18%), but it misses seed 7 level 4 (464,368). Sparse then full scan with a 4 block margin
  12.7 s (+41%). The committed version uses margin 0 to 3; the probe below is clean with it, but its cost is still
  over the 5% target.
- Hybrid probe: seeds 2, 7, 8, 11, 21, 2026 over a 1024 block coastal area, levels 1 to 4: 0 hidden.
- Headless captures (software Vulkan under Xvfb, seed 7) at 260 to 3300 blocks showed water everywhere they
  looked. The captures did not reproduce a visible vanish, and I could not pick out the 16-block hidden cells by
  eye, so no before/after image shows the fix.

## Not verified
- Nothing seen on a real GPU. No PC screenshot yet.
- Whether the vanish Nate sees is this hidden-cell gap. It fits the symptom (solid ground at sea level in a
  coarse cell), but the cells are small, so a patch of sand in far water is the expected look.
- Depth precision (Depth32Float, near 0.3, far 9000) was checked as an alternative and not reproduced.

## Next
1. Cut the cost to 5%: a cross-level cache of fine heights reuses only overlapping footprints, so it
   will not do it alone. Realistic routes: cache the trail distance and sea-floor noise per column, or a
   cheaper base height used only for the sparse pass. Measure with `bench` before merging.
2. Coordinator: capture the sea at a few coastal far poses on the PC, before and after.
