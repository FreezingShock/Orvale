# 6 Dec 2026: Trails route round water

## Made
- Trails are A* routes over land (`route_on_land`, `plan.rs`), with a shore penalty. Decision: `memory/decisions/2026/2026-12-06-trails-route-around-water.md`.
- `terrain::coarse_height` and the `offshore` helper, extracted from `shape` with no change to the output (digests checked before routing).
- `WorldPlan.trails` holds the polyline for each route. `TrailIndex` is a dense 64-block grid.
- New `tests/trails.rs`: trails stay on land, no path tile is under the sea or in the ocean, routing is deterministic.

## Grade follow-up (same PR)
- Route cost: each step costs `len * (1 + 6 * grade)`; steps steeper than `ROUTE_MAX_GRADE` (1.5) are not allowed. Search margin 320 blocks. Test `trails_keep_their_grade_under_the_cap`: sampled grade at most 2.0.
- Routed trails with the cap: seed 7 7/7, seed 2026 3/7, seed 1 6/7, seed 42 3/7. Without the cap 2026 was 6/7 and 42 was 5/7, so the cap drops 3 trails on 2026 and 2 on 42. Those landmarks are not joined by a trail. Decision needed: keep dropping them, or allow a steeper fallback with switchbacks.
- Digests for the final routing: seed 7 91302008f474bace, seed 2026 705b6ac85e1b5f31, seed 1 b341f4f2b87eaefc. These replace the values above.
- Bench `bench 7`, two runs each, against main: level 2 0.67 to 0.71 s on main, 0.71 to 0.74 s on this branch; level 4 0.36 to 0.38 s main, 0.38 to 0.39 s here. About 5%.
- Captures, seed 7 trail at (-80, 304), before (main) and after, in `/mnt/project-files/ocean-islands/captures/`. Both top-down and side views.
- Map: `/mnt/project-files/ocean-islands/after_v4_grade_seed7_map.png`.

## Verified
- `cargo test --release -p terrane_core`: all pass, including `ocean` and `trails`.
- Routed trails: seed 7 7/7, seed 2026 6/7, seed 1 7/7, seed 42 5/7. Unrouted trails are dropped, not drawn over water.
- Bench `bench 7`, two runs each, base vs this branch: level 2 0.67 to 0.77 s base, 0.76 to 0.76 s new; level 4 0.34 to 0.42 s base, 0.38 to 0.39 s new. Inside noise on the 4-core box. The first version of the index was about 2x slower and was replaced with the dense grid.
- Plan creation: 16 to 24 ms per world.
- Map `worldmap 7`: trails now bend round the lakes (`/mnt/project-files/ocean-islands/after_v3_paths_seed7_map.png`).
- Digests after routing (seed 7, 2026, 1): e61448fa4cc51513, 12aaeb3a1f5f564f, 29e7ada8ef465f73. These replace the speck-tweak values in the island session log.

## Not verified
- Not seen in the renderer. The path tiles are only checked on the CPU.
- Routes can be dropped when no land path exists in the box. Count is above, but the players' experience of a missing trail is not checked.
- This branch sits on top of PR 377's commits. Once 377 merges, rebase so the diff is only this work.

## Next
- Look at a capture of a route around a lake (PC or capture preset).

## Switchback fallback (PR 393)
- A route that the grade cap cuts off gets a fallback at no grade cap, with a steep cost (`ROUTE_STEEP_COST` 30 per unit of grade past the cap). `WorldPlan.steep` marks those trails.
- Routed now equals the number of pairs land can join at all (`joinable_routes`): seed 7 7/7, seed 2026 6/7, seed 1 7/7, seed 42 5/7. Four of the joins on 2026 and 42 are steep fallbacks. The two missing pairs on 2026 and 42 are separated by water in the grid; a wider search (margin 700) finds no land route for them either.
- Caveat: fallback routes are not carved into switchbacks. They are A* paths that may climb steeper than the cap. The grade test skips them. Carving is not done yet.
- Digests now: seed 7 91302008f474bace, seed 2026 d900dc5e22733cec, seed 1 b341f4f2b87eaefc.
- Maps: `/mnt/project-files/ocean-islands/after_fallback_seed{7,2026}_map.png` and `before_fallback_seed{7,2026}_map.png` (before = main).

## Switchback carving (PR 393)
- `carve_switchbacks` cuts each steep fallback step into zig-zag legs, each under the cap (target 0.8 of the cap), swinging at most 40 blocks sideways. A step is only cut when every turn is land; otherwise it is kept.
- Test `trails_keep_their_grade_under_the_cap` now covers every trail, fallbacks included. Measured worst grade over the polylines (cell-level): seed 7 0.59, seed 2026 0.98, seed 1 0.91, seed 42 1.12.
- Digests unchanged by carving (spawn-area chunks do not touch those trails): seed 7 91302008f474bace, seed 2026 d900dc5e22733cec, seed 1 b341f4f2b87eaefc.
- Bench `bench 7`: level 2 0.72 to 0.77 s here against 0.64 to 0.65 s on main; about 10%, the largest number so far. Needs a re-check on the PC.
- Not captured in the renderer. Switchback routes are not in the posted maps either.

## Update: near-trail mask (PR 397)
- Made: 16-block near-trail mask and 16-block trail query in plan.rs. Exact: digests unchanged, trails 5/5, ocean 9/9, core suite passes.
- Bench (chunk level 2, fair vs main): main 0.66 to 0.74 s, branch 0.69 to 0.79 s, about 5%, inside noise.
- Switchback capture: seed 2026 route 2 near (-64, 64). Before and after top views are identical (expected). A clear zig-zag is NOT confirmed in any capture. Frames: /mnt/project-files/ocean-islands/switchback/.
- Not verified: GPU look check; PC bench recheck (waiting on the PC coordinator slot).
- Next: confirm the switchback on a camera path that follows the trail, then decide on water-split pairs (bridges or ferries) with Nate.
