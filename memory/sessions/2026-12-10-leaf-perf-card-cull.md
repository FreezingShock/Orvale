# Leaf perf pass: cull far cards in the vertex shader (10 Dec 2026)

## Made
- vs_main collapses leaf-card vertices (kind 6/7, own colour) farther than CARD_NEAR + 1 blocks to one point off
  screen. fs_leaf already discarded those pixels, so the look is unchanged; the raster and fragment work goes.

## Verified
- Headless leaves_close/30/80: pixel-identical to main (diff bbox None).
- PC baseline before (e8675a6e, Fancy p50/p99 ms): close 19.3/21.2, 30 22.0/22.8, 80 21.7/22.6, forest 20.9/27.5.

## Not verified
- PC A/B after this PR. Vertex count unchanged (cards still in the buffer); next: mesh-side card count by distance.
