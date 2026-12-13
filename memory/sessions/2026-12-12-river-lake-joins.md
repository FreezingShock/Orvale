# River and lake joins (12 Dec 2026)

## Made
- Cause found: a river's banks and valley floor (`carve_river`) lifted the lake bed inside a lake, and the lake's own sloping shore stood as a strip between a river channel and the lake. Both showed as dry walls with foam on each side.
- `terrain::shape`: inside a lake the river never raises the bed, its trench eases into the lake bed, ground between a channel and the lake sinks to a shallow bed, and the river's level eases down to the lake's as it runs in (no step the moment the basin begins). River water inside a lake basin now takes the higher of the two tops instead of the lake's alone.
- New probe `joinprobe` (wall counts, `map`, `row`), test `tests/lake_joins.rs`, capture presets `lake_join`, `lake_join_close` (seed 7).

## Verified (and how)
- Wall columns in the probe scan (reach 400): seed 7 267 to 19, seed 2198 532 to 91, seeds 1 and 2026 unchanged (3, 2). `lake_joins` test fails before, passes after. `cargo test --release -p terrane_core` all pass.
- Load: `bench 7` generate 3.44 to 3.51 s after, 3.47 to 3.48 s before (noise).
- Lavapipe captures before and after (`/mnt/project-files/river-lake-joins/`).

## Not verified
- Not seen on a real GPU. Mac and Windows builds (CI).
- Sea mouths: 2-block step where a river at SEA+2 meets sea-level water remains (mouthprobe contacts unchanged). Tried a grade cap per drainage hop to a sea or pit outlet (0.95 and 1.5 per hop, 4 hops): contacts rose on seeds 1 and 2026 (4 to 16, 15 to 40), reverted. Easing the level at the lake edge only moves the step; WATER_STEP quantising makes a 49 to 47 fall wherever the river's level crosses 49.

## Next
- Mouth steps need a different idea: put the last fall inland by capping the river by distance to the open water (geometric, not by node hops), or a finer step near sea level.
- Remaining small walls: single-column flecks at lake rims (seed 2198 -48,144; 336,-48).
