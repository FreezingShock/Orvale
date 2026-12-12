# 2026-12-12 trail fade dirt
## Made
Trail fade (the coarse band at the path edge) now goes to grass on steppe and to gravel on highland; desert (sand) and snow (snow) already did. Dark coarse-dirt patches at trail edges no longer read as holes.
## Verified
terrane_core tests, trail_profile and lod_match pass. Headless capture of trail_s1 (steppe) shows clean edges (/mnt/project-files/paths-overhaul/trail_s1_no_dirt_edge.png).
## Not verified
Highland gravel fade on screen; real GPU. Separate steppe coarse-dirt patches away from trails remain by design.
## Next
PC re-check of highland and trail_s1.
