# 2026-12-22 garden build fast

The Garden took 8 to 11 s to fill in after a portal trip on the PC (307 chunks), home under 2 s (2,307 chunks).

## Made
- `garden_layout/memo.rs`: a small per-thread table for answers that depend only on (x, z). `column`, `ground_natural`
  and the new `reaches` use it.
- `garden_layout::ColumnCells`: one column's cells in turn; the waterfall that lands there is found once, not per cell.
- `overlay` asks the water, lamp and building passes only where `reaches` says they can place something. Small trees are
  looked at from 8 blocks, not the old oak's 28.
- `thinway::dimension_blocks` keeps the last block id it looked up; `gen::authored_chunk` fills a plain array and packs
  it once, instead of repacking the chunk for each new block kind.
- `crates/orvale_core/examples/gardenbench.rs`: ms a chunk per level of detail, and a digest.
- No toggle: the output is the same, and the old path would be a second copy of the layout.

## Verified (4-core cloud box, main 991bc26 against this branch)
- Whole map at four levels of detail: digest e23928262e2987c8 before and after.
- One thread, near the arrival: 18.9 to 2.5 ms a chunk (level 0), 21.3 to 3.4 (level 1), 5.2 to 1.0 (level 2).
- Whole map, 4 threads, level 0: 8.3 s to 1.2 s.
- New tests: a skipped pass has nothing to place; only old oaks reach far; the memo never mixes columns up.

## Not verified
- The PC: how long the Garden now takes to fill in, and how many frames over 50 ms are left. No render change.

## Next
- PC run of `dimension_stress.input`. The 683 ms swirl came from too few chunks being built in time (nearest missing at 46
  blocks, the swirl waits for 48), so `VEIL_NEAR` stays until the PC says it still happens.
- One `ambient_sounds` step took 36 ms in the Garden. Its biome look-up is not the cause (0.1 ms at most, cold), so it
  is another stall while the build threads are busy.

## Lessons
- A fixed map asks the same column many times (pitfalls, worldgen).
