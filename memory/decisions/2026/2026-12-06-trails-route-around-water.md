# Trails route over land, round water

Status: Accepted (6 Dec 2026). Replaces the straight landmark-to-landmark trail lines in `plan.rs`.

## Decision
- Each trail is an A* route on a 16-block land grid inside the two landmarks' box plus 200 blocks (`route_on_land` in `plan.rs`). A cell is land when `terrain::coarse_height` is at or above sea level, or it is inside a landmark's footprint.
- Each step costs more with its grade (`len * (1 + 6 * grade)`), so trails wind round hills and switchback up slopes. Steps steeper than 1.5 blocks per block are not allowed (`ROUTE_MAX_GRADE`).
- Cells near the shore (under sea + 4) cost 3 extra, so trails keep off the beach and the trail levelling does not cut into the sea.
- A route with no land path, or no path under the grade cap, is dropped (empty polyline, no trail). It is never drawn across water.
- `coarse_height` is the sea floor, basins and islands without landmarks or trails. It is a pure function of the seed, so the plan can route before any chunk exists.
- Trail distance is answered from a dense grid of 64-block squares (`TrailIndex`). Exact for distances under 64 blocks, which is all the callers use.

## Consequence
- Trail lines change for every seed. Digests changed (see the session log).
- `WorldPlan::new` takes about 15 to 25 ms more per world.
