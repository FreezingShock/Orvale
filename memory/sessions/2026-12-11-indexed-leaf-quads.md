# 2026-12-11 Indexed leaf quads, stage 1 (CPU path)

## Made
- `TERRANE_LEAF_INDEXED=1` (default off): `leaf_index.rs` stores the leaf part four vertices a quad (mesher.rs), the pool draws it with one shared u32 index buffer (`draw_indexed`, base vertex = leaf start, 4-aligned with up to 2 padding vertices), the shadow pass too (`Pool::draw_shadow`). Instance bit 20 tells `vs_main` the card number is `vertex_index / 4`. With the toggle on the GPU culler is off (CPU path), because it writes plain draw arguments.

## Verified (and how)
- Cloud box, 4 cores, lavapipe, seed 7, `TERRANE_AB_NO_INDIRECT=1`: `pool_gpu_mb` 605.8 -> 454.4, leaf 381 -> 254 MB. Captures leaves_close and leaves_30: with the card-thinning random number forced equal in both modes, 0 differing pixels; with the real hash leaves_close differs in 1,296 of 921,600 pixels (far card thinning only, which uses a different random number). 320 terrane_app tests and 299 terrane_core tests pass.

## Not verified
- Anything on a real GPU, the Mac, or frame time. Whether the index draw costs time on the CPU path (more state changes: none added, one index bind per leaf draw).

## Next
- Stage 2: port the GPU culler to indexed draw arguments (`DrawIndexedIndirect`, 20 bytes) so the PC gets it without the CPU path. Free empty pool pages. PC batch step 8.
