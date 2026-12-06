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
