# Crossfade: radius floor of 6, and no crossfade on leaves

Status: Decided (4 Dec 2026, Nate, via the coordinator; PR re-land of the LOD crossfade).

## Decisions
- **The view radius is at least 6 chunks** (`lod::MIN_RADIUS`). At radius 2 the bands overlap, so some fragments are drawn twice and others not at all. That was the full-screen dither on the PC. Radius 4 fails from some camera spots, radius 6 never did in scans. A smaller setting is raised to 6.
- **Leaves take no crossfade.** Nate's rule is that leaves stay transparent and bushy at every distance. The dotted stipple on far canopy comes from two copies at different depths showing different holes, and it cannot be hidden cheaply. A ring's leaves therefore switch whole at the edge.
- **Six ring slots** (`RING_SLOTS`, `RINGS` in both shaders), so the menu's six detail levels crossfade.

**How to apply:** do not lower `MIN_RADIUS` without re-running `keep_draws_each_fragment_at_least_once_and_only_in_bands` and `seamscan`. Do not add the crossfade back to `fs_leaf` without a new decision.
