# Garden chunks built a column at a time

## Made
- PC stress run (main b5746b80): 56 PASS, 10 FAIL; every fail was "chunks at least 30 (got 20)" right after
  entering the Garden. Cause found by reading: the authored world called `garden_layout::cell` per cell, and each
  call worked out its column again: 32,768 column computations per chunk.
- `gen::BlockFn` is now a column fill `f(x, z, y0, step, out)`; `garden_layout::cell_in(&Column, ..)` (cell with the
  column known); `thinway::dimension_blocks` works each column out once and skips cells over `top + 64`.
  About 32x fewer column computations per chunk (estimate, not benched).
- garden_spawn_views.input: dropped the `stand` by a wall that blocked the walk-in (all 3 PC runs stayed home).

## Verified
- New test `garden_columns_match_the_layout_cell_by_cell` (column fill == cell for 7 columns, y 0..160); terrane_core
  dimension tests; boundary guard.

## Not verified
- Garden chunk rate on the PC: re-run dimension_stress.input; the chunk count after entry should rise.
- PC stress run: swaps 0.2-3.0 ms, preload 10-31 ms, peak working set 2177 MB (main world at spawn 1552 MB).
