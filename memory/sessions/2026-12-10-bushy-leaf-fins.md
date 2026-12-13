# 2026-12-10 Bushy leaf fins replace leaf cards

## Made
- Leaf cards (soft and classic, `TERRANE_CARD_STYLE`) removed. At leaf quality 2+ on the finest ring, leaf faces are
  drawn dense (12% holes, shader kind 5) and each exposed face grows fins (kind 7), from the geometry of Optimized
  Bushy Leaves' `base_bushy_leaves1..4` models (github.com/B1uberri/Optimized-Bushy-Leaves): full cube + double-sided
  "bush" planes culled with their face. Here: two vertical spokes per side face (0.25 to 1.0 block from centre, 12.5
  to 37.5 deg off normal, 0.15 overhang top and bottom), two crossed planes ~100 deg apart above tops and below
  bottoms (0.5 block, rescaled 1/cos 22.5), four variants per cell from the world-position hash.
- Fins are dense at the root (15% holes) and ragged toward the tip (+45%); dropped past 110 blocks.
- Toggle: `TERRANE_LEAF_FINS=0` turns fins off (faces get quality-1 holes).

## Verified
- Release build, terrane_core tests. Headless lavapipe captures leaves/_close/_mid/_edge/_far, main vs this branch,
  in /mnt/project-files/bushy-leaves/v3_*.png.
- Leaf-pass quads (temporary counter in `expand`, same presets, seed 7): main 4.74M, fins 2.18M (-54%). Sampled
  every 200 chunks, so approximate.

## Not verified
- No real GPU run and no frame-time bench. Close up the canopy reads more cube-shaped than the cards did.

## Next
- PC A/B (TERRANE_LEAF_FINS=0 vs default) through the PC queue. If close-up still reads cubic: add fins on cell
  edges/corners, or round outer cube corners with a corner hole mask.

## Round 3 (same day)
- Corner fins (a third side fin at 45 deg) tried and dropped: no visible gain in captures, +1 quad per side face.
- Leaf texels are 1/32 block within LEAF_FINE (5 blocks) of the eye, 1/16 out to 36 as before. Close canopies read as
  small leaves instead of big squares (v5_*.png). The step at 5 blocks dissolves by screen dither from 3.5 to 7 blocks, always on (v6_leaves_close.png).
