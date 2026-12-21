# Garden site plan, door-path hierarchy, yard walls (21 Dec 2026)

## Made
- `garden_layout/sites.rs`: reserved boxes (market stall, festival square, greenhouse, orchard, animal pens). Crops,
  verge walls and hedges inside a box become turf; paths, channels and water stay; trees keep 4 blocks out.
- docs/game/GARDEN_SITE_PLAN.md (boxes, rules) and docs/game/GARDEN_BRIEF.md (story, palette, path hierarchy, standards).
- Fletcher's Lodge moved from (-23, 125) to (-44, 113), clear of the festival square.
- Door paths: cobble apron, gravel-brick pavers, packed path with coarse-dirt edges, flared mouth in the main path's
  mix; slabs match the material. `cobble` counts as path surface.
- Yard walls: two courses, a lantern post every fifth cell.

## Verified (and how)
- `cargo test -p orvale_core` passes. A top-down capture showed the cookhouse ring generated (it was only one block
  high, which is why the PC frames missed it).

## Not verified
- No capture of the new walls, moved lodge or door-path materials. Barrels and crates were not trimmed (PR 1787 KNOWN list).

## Next
- Market, festival and greenhouse PRs take their boxes from the plan. Turn the study once PR 1786 lands, re-routing its walk.
