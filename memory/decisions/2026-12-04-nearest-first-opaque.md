# Opaque chunks draw nearest first (TERRANE_SORT_OPAQUE)

Status: Decided, default on. Toggle `TERRANE_SORT_OPAQUE=0` or `off` restores slot order for an A/B run.

- Opaque chunk draws are ordered by distance from the camera, nearest first, so the depth test rejects hidden terrain
  before it is shaded. The measured solid overdraw was 2.2x to 3.5x (session log 2026-12-04-cull-measure-overdraw).
- GPU path: the culler writes each slot's draw to its rank (`Page::order`, `pool::draw_rank`), and pages are drawn in
  order of their nearest chunk. CPU path (Metal): visible chunks are sorted before the draw.
- Leaves keep page order. Sorting them moved more pixels than sorting opaque faces did (lavapipe captures).
- Pixel check on lavapipe, seed 7, against the unsorted run: spawn 0, sea_high 0, far_view 2, village_windows 4,
  shadow_close 28, ring_water 20 differing pixels out of 921,600. The differences are at coplanar opaque faces, where the
  first drawn face wins at equal depth. Not a full pixel match.
