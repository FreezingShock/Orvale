# 2026-12-12 path cairns (idea, not built)
## Made
Nothing. Slabs (#1100), stairs (#1101) and per-biome path material (#1106) are merged.
## Verified
n/a
## Not verified
n/a
## Next
Cairn marker at the cut ends of walkable trail runs (plan.rs `trail_segments` knows the run ends). A cairn stands above the ground, so it cannot be a terrain column without changing heights and raising the LOD seam totals (lod_match limits 745/2600/745). Build it as a feature/prop pass (small stacked stones, deterministic from the seed and run end), with its own seam and gen-cost checks. Nate has not asked for it; coordinator said leave it for later (12 Dec).
