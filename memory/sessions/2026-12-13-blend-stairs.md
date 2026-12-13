# 2026-12-13 Blend: stairs

## Made
- Stair treads at the cell top take a fringe from level neighbours (`Mesh::shaped_fringe`, app appends words after the quad words). Stairs never spill. Ranks by name in `blocks::blend_ranks`. Toggle `TERRANE_STAIR_BLEND=0`. Lab row G.

## Verified (and how)
- `cargo test --release -p terrane_core -p orvale_core` passes. Before/after capture on lavapipe: `/mnt/project-files/blend-audit/stairs_before_after_g_top.png` shows grass fraying onto stair treads.

## Not verified
- Real GPU / Mac. No bench. No unit test for the stair path (needs the stair shape rule registered); only the capture.
- Slab/stair side faces; new biome ground (PR #1193 not on main yet).

## Next
- Re-audit with Cherry/Maple ground when #1193 lands.
