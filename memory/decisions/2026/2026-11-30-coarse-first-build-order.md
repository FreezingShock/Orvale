# Coarse-first build order for far terrain

Status: Decided (30 Nov 2026, thread "Fill far terrain coarse-first"; Nate asked for innovative load-time techniques)

## Decision
- The app builds the view in `lod::load_order`. Two tiers. First, every chunk whose centre is within
  `lod::NEAR_BLOCKS` (208 blocks) of the camera, nearest first, whatever its level, so there is no hole around the
  player. Then the rest, coarsest level first, nearest first within a level. The old `dist >> 2*lod` bias is gone.
  (Changed 30 Nov, follow-up: the first version put only the 3 by 3 full-detail columns first, which left a
  sky ring around the player for about 5 s.)
- Far levels (3 and up) never plant single trees; the far tree pass reads the ground height directly, not
  a full column (output unchanged, checked by fingerprint).

**Why:** on one thread, the horizon (level 3 and up) finished at 8.75 s and the ground under the camera at 1.5 s.
Coarse first, with the far pass fixed, gives 2.2 s and 0.08 s (seed 7, bench, Linux container).
**How to apply:** any change to the build order goes through `lod::load_order` and its tests. The camera's
ground tier stays first; do not give level 0 the horizon's place. Re-measure with the bench phase 3.
