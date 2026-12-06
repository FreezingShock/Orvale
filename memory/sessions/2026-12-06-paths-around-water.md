# 6 Dec 2026: Trails route round water

## Made
- Trails are A* routes over land (`route_on_land`, `plan.rs`), with a shore penalty. Decision: `memory/decisions/2026/2026-12-06-trails-route-around-water.md`.
- `terrain::coarse_height` and the `offshore` helper, extracted from `shape` with no change to the output (digests checked before routing).
- `WorldPlan.trails` holds the polyline for each route. `TrailIndex` is a dense 64-block grid.
- New `tests/trails.rs`: trails stay on land, no path tile is under the sea or in the ocean, routing is deterministic.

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
