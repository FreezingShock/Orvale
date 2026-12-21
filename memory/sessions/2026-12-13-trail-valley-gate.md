# 2026-12-13 trail valley gate
## Made
Gate in `Terrain::shape` (trail skipped where carved ground is over MAX_RAISE off the profile), `Terrain::natural_height`, test `trail_causeway.rs`, before/after captures on seeds 7, 2026, 42 (/mnt/project-files/paths-overhaul/causeway-fix/).
## Verified
terrane_core and orvale_core tests pass (trail_profile adjacency, lod_match, new causeway test). Headless captures (software GPU) show the cliffs gone.
## Not verified (updated)
Real GPU; gen cost bench (one extra subtraction per column near a trail, not measured); whether long trails now have too many gaps in mountains (path tiles fell about 60% on seed 7: causeway tiles are gone).
## Next
A hand check of a mountain trail on the PC; if gaps are too frequent, give the plan a profile built from the carved ground instead of base height.

## Update: profile from the carved ground
Routes unwarped to their real positions and levelled on the carved ground (plan.rs `unwarp`, `Terrain::trail_ground_height`). Verified: causeway test 0 bad on 4 seeds, trail_profile and lod_match pass, centre-line samples are path 86-91% (the rest sit in landmark pads), bench 7 equal to main within noise (3.25-3.43 vs 3.26-3.29 level 4 column), captures main vs fix in /mnt/project-files/paths-overhaul/carved-profile/. Not verified: real GPU; trails that cross wide valleys still end there (by design).
