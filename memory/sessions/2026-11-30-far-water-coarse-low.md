# 2026-11-30: far water hidden at coarse levels (thread "Keep far water from vanishing")

## Made
- `crates/terrane_core/src/gen.rs` `columns()`: at levels 2 and up, a column near the sea line (3x3 window
  within 12 blocks of SEA) now takes the lowest fine ground inside its own cell, not the window's centre
  heights. The scan stops at the first fine column under SEA, since that already makes the cell water.
  Far from the sea the window is unchanged.
- `crates/terrane_core/tests/coarse_water.rs`: new test. Seeds 7 and 2, levels 1 to 4, a 512 block area on the
  coast. Fails on the old code at seed 7 level 3, passes now.
- `PITFALLS.md`: one entry on the window.
- `crates/terrane_core/src/world.rs` `padded()` (seam pad): an open side face (a neighbour drawn at another
  level) used to be padded with air, which walled off water running on past the seam and showed as vertical
  streaks. Now, when this chunk's own edge holds water, the neighbour's edge is padded from its columns
  (`gen.columns`) with the same water rule as `gen::build`, so no neighbour chunk is generated. Top and bottom
  open faces are unchanged.
- `crates/terrane_core/tests/water_seams.rs`: new test. Camera (250, 120, 100), lod::select with 4 levels, no
  water walls inside the sea at level seams. Passes in 3.1 s; fails on the old `world.rs`.

## Verified
- `cargo test --release -p terrane_core`: all pass, including `coarse_water`, `water_levels` and
  `water_seams`.
- `rustfmt --check` on `world.rs` and `water_seams.rs`: clean.
- Seam probe (scratch, deleted): at camera (250, 60, 100) the false side walls at the shore went from 7,067 to
  0, and the total side-wall count stayed about the same (102,436), so the pad moves walls rather than removing
  them everywhere.
- Lavapipe captures of `ring_water` before and after (`/home/claude/shots/crop_compare.png`): the vertical
  streaks are much fainter after the pad. A blocky step pattern on the water remains; see Not verified.
- Scratch probe (deleted, not committed): on seeds 2, 7, 8, 11, 21, 2026 the old `low` hid fine water in 7 level-4
  columns on seed 7 (and 1 at level 3). With the fix, 0 hidden on all six seeds, levels 1 to 4.
- Every water column at levels 0 to 4 on seed 7 already had its +y water quad, so the mesher and the draw path
  were not dropping water. The gap was in generation.
- Bench (`bench -- 7`, this container, 2744 chunks, `mesh_seams`). Older numbers from before the seam pad, on
  an older main: 9.0 s before, full exact scan 17.9 s (+99%), sparse only 10.6 s (+18%, misses seed 7 level 4
  at (464,368)), hybrid with `MARGIN = 4` 12.7 s (+41%).
- Current numbers, same container, run after the seam pad: this branch 10.5 s total (level 4 alone 3.9 s).
  Current `origin/main` (69427ba) 5.4 s total (level 4 1.3 s). That is +94%. Single runs, so treat them as
  rough. The biggest gap is at level 4, where the exact scan runs most.
- `MARGIN = 4` in `gen.rs` gives a full scan when the sparse minimum is SEA to SEA+3, so "0 to 3 blocks above
  the sea line" in this note is the same rule.
- Cost target (5% of the bench) is not met. The seam pad is part of the new cost, not the generator only.
- Hybrid probe: seeds 2, 7, 8, 11, 21, 2026 over a 1024 block coastal area, levels 1 to 4: 0 hidden.
- Headless captures (software Vulkan under Xvfb, seed 7) at 260 to 3300 blocks showed water everywhere they
  looked. The captures did not reproduce a visible vanish, and I could not pick out the 16-block hidden cells by
  eye, so no before/after image shows the fix.

## Not verified
- Nothing seen on a real GPU. No PC screenshot yet.
- Whether the vanish Nate sees is this hidden-cell gap. It fits the symptom (solid ground at sea level in a
  coarse cell), but the cells are small, so a patch of sand in far water is the expected look.
- Depth precision (Depth32Float, near 0.3, far 9000) was checked as an alternative and not reproduced.
- Blocky colour mosaic mid-lake on the chunk grid (Mac capture, ring_water): not diagnosed. Likely one depth
  per coarse cell from `seabed::water_depths` using `c.height`. A fix needs per-corner depth, which needs a
  vertex channel; not designed yet.
- Dotted water speckle on the mid-left shoreline (Mac capture, far_view): not diagnosed.
- Teal vertical marks in ring_water: probably seagrass props, not checked.

## Next
1. Cut the cost toward 5%: waiting on worldgen's `Terrain::may_be_below(x, z, level)`, which would let the
   exact scan skip cells that cannot be below the sea. Do not touch `terrain.rs`. Measure with `bench` before
   merging.
2. Coordinator: capture the sea at a few coastal far poses on the PC, before and after.
3. Tell the coordinator `world.rs` `padded()` changed, since other threads may edit it.
