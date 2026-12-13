# 2026-12-13 trail valley gate
## Made
Gate in `Terrain::shape` (trail skipped where carved ground is over MAX_RAISE off the profile), `Terrain::natural_height`, test `trail_causeway.rs`, before/after captures on seeds 7, 2026, 42 (/mnt/project-files/paths-overhaul/causeway-fix/).
## Verified
terrane_core and orvale_core tests pass (trail_profile adjacency, lod_match, new causeway test). Headless captures (software GPU) show the cliffs gone.
## Not verified
Real GPU; gen cost bench (one extra subtraction per column near a trail, not measured); whether long trails now have too many gaps in mountains (path tiles fell about 60% on seed 7: causeway tiles are gone).
## Next
A hand check of a mountain trail on the PC; if gaps are too frequent, give the plan a profile built from the carved ground instead of base height.
