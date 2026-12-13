# 2026-12-11 Indexed leaf quads, stage 2 (GPU culler)

## Made
- `gpu_cull.wgsl` writes 5-word `DrawIndexedIndirect` entries for the leaf half when `TERRANE_LEAF_INDEXED=1` (flag in `eye.w` bit 1); the page's args buffer is 20 bytes a leaf slot then. `Pool::draw_indirect` uses `multi_draw_indexed_indirect` for leaves; leaf records carry the aligned start and `INDEXED_BIT`. Leaf parts the mesher could not compact (none seen) have count 0 in the culler and are drawn directly by `draw_plain_leaves`. The CPU-path fallback of stage 1 is gone. A stderr line says which draw path runs.

## Verified (and how)
- Cloud box (4 cores, lavapipe, seed 7), GPU culler active (stderr line): pool 605.8 -> 454.6 MB; leaves_30 identical, leaves_close differs in 1,296 of 921,600 pixels, the same 1,296 as the CPU path (far card thinning uses another random number). terrane_app tests pass.

## Not verified
- Real GPU (PC) and Mac. Frame time. The plain-leaf fallback path was not exercised (no chunk failed to compact).

## Next
- PC batch step 8. Free empty pool pages.

## Pool page trim (`TERRANE_POOL_TRIM=1`, default off)
- `Pool::trim` (run on each insert) gives a non-first page's vertex and fringe buffers back after 20 s of pool time with no chunk in it (about 38 MB a page); the retired page is reused first when a page is needed. Unit test covers the page bookkeeping. Verified only that a capture with the toggle on runs without a validation error and the pool is unchanged when no page empties. The size of the saving after a real flight is NOT measured (the software renderer cannot fly far enough); expect it to be small when the view stays full. Needs a PC flight with `TERRANE_MEM_LOG`.
