# Heavy plant LOD (14 Dec 2026)

## Why
PC A/B (coordinator, 14 Dec): double plants +0.3 ms in dense meadow, small fern rework +0.08 ms props pass on tall_pine. Perf must not drop.

## Made
- `terrane_props::PropTraits.heavy`: a heavy prop draws its half-detail mesh (all instances, not the thinned far subset) once its chunk's box is further than `heavy_near()` (12 blocks, `TERRANE_HEAVY_LOD=<blocks>`; 0 = always half, large = off). The chunk the camera stands in has distance 0, so plants in it keep full detail whatever their own distance: the step is chunk-grained.
- `sprites::world_heavy`: ferns (fern, fern_maple, bracken) and the double-tall plants (grass_double, fern_double, fern_maple_double).
- Half detail: fern 582 vs 2568 vertices, double fern 1152 vs 5100, double grass 756 vs 3144.

## Verified (and how)
- Library and props tests pass; release build; lavapipe capture of tall_pine with `TERRANE_HEAVY_LOD=0` (worst case, half detail everywhere, 4 blocks away): /mnt/project-files/tall-plants/tall_pine_half_detail_worst_case.png. Still reads as a fern, chunkier.

## Not verified
- GPU gain: needs the PC A/B, tall_pine and tall_meadow, `TERRANE_HEAVY_LOD=9999` vs default.
- The CPU p99 +0.5 ms on the small fern A/B: no cause found; the mesher builds the same number of props, so it may be noise from the other game open on the PC.

## Next
- If the gain is too small, lower `heavy_near` or move the step to per-instance distance (instance data carries the cell).
