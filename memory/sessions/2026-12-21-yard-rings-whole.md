# Whole yard rings (21 Dec 2026)

## Made
- Yard ring walls are left open only on the path's own cells, no longer within 2 blocks of any path, so each house has
  one near-whole perimeter with a gate on its front. New test `house_yard_rings_are_whole` (at least 80% of ring cells
  are wall, gate or path).

## Verified (and how)
- Garden tests pass. Top-down headless captures (/mnt/project-files/garden-layout/top_*.png) show the grower home and
  lodge rings whole with lantern posts and a front gate.

## Not verified
- No GPU check. The lodge site at (-44, 113) sits in a levelled bowl cut into the slope; it reads as a pit from above.

## Next
- Soften the lodge bowl (terrace steps) or move the lodge to flatter ground.
