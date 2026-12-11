# 2026-12-11 Indexed leaf quads, stage 2 (GPU culler)

## Made
- `gpu_cull.wgsl` writes 5-word `DrawIndexedIndirect` entries for the leaf half when `TERRANE_LEAF_INDEXED=1` (flag in `eye.w` bit 1); the page's args buffer is 20 bytes a leaf slot then. `Pool::draw_indirect` uses `multi_draw_indexed_indirect` for leaves; leaf records carry the aligned start and `INDEXED_BIT`. Leaf parts the mesher could not compact (none seen) have count 0 in the culler and are drawn directly by `draw_plain_leaves`. The CPU-path fallback of stage 1 is gone. A stderr line says which draw path runs.

## Verified (and how)
- Cloud box (4 cores, lavapipe, seed 7), GPU culler active (stderr line): pool 605.8 -> 454.6 MB; leaves_30 identical, leaves_close differs in 1,296 of 921,600 pixels, the same 1,296 as the CPU path (far card thinning uses another random number). terrane_app tests pass.

## Not verified
- Real GPU (PC) and Mac. Frame time. The plain-leaf fallback path was not exercised (no chunk failed to compact).

## Next
- PC batch step 8. Free empty pool pages.
