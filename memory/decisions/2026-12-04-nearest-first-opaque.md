# Opaque chunks draw nearest first (TERRANE_SORT_OPAQUE)

Status: Decided, default off. Set `TERRANE_SORT_OPAQUE=1` (or `on`) to draw nearest first for an A/B run.

Why off: coplanar opaque faces resolve by draw order, so with sorting on those pixels can change as the camera
moves and flicker. Turn it on only after the Mac and PC timings show a real gain, or after the coplanar faces are
fixed at their source (duplicate faces removed), which would make the picture order-independent.

- Opaque chunk draws are ordered by distance from the camera, nearest first, so the depth test rejects hidden terrain
  before it is shaded. The measured solid overdraw was 2.2x to 3.5x (session log 2026-12-04-cull-measure-overdraw).
- GPU path: the culler writes each slot's draw to its rank (`Page::order`, `pool::draw_rank`), and pages are drawn in
  order of their nearest chunk. CPU path (Metal): visible chunks are sorted before the draw.
- Leaves keep page order. Sorting them moved more pixels than sorting opaque faces did (lavapipe captures).
- Pixel check on lavapipe, seed 7, against the unsorted run: spawn 0, sea_high 0, far_view 2, village_windows 4,
  shadow_close 28, ring_water 20 differing pixels out of 921,600. The differences are at coplanar opaque faces, where the
  first drawn face wins at equal depth. Not a full pixel match.

Correction (same day): the lavapipe A/B above is not evidence either way. Two runs with sorting off, same binary and
settings, differed by 870 px on far_view and 32 on sea_high (with TERRANE_CAPTURE_HOLD=5). So the captures are not
repeatable run to run, and the 0 to 28 px difference from the sort test sits inside that noise. Pixel identity is
unproven.
