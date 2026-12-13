# Leaf perf pass 2: half the cards past ~20-30 blocks (10 Dec 2026)

## Made
- Odd cards carry occlusion level 2 (cards have no occlusion; vs_main forces ao 1 for cards). vs_main collapses
  odd cards past CARD_LOD 20 + per-card 0-10 blocks, so far crowns draw half the cards with no visible line.

## Verified
- Headless vs main: leaves_close 0.08%, leaves_30 1.55%, leaves_80 0.41% pixels changed (>24/255); side by side
  identical to the eye. Sheets: bushy-leaves/sheet/*_perf2.png.

## Not verified
- PC A/B. Vertices are still in the buffer (raster/fragment saved, vertex shading not).
