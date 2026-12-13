# 2026-12-11 Mesh class pass (thread "Cut chunk meshing cost")

## Made
- (Second PR) the class pass reuses the last block's answers over runs of one block: total 104.98G Ir (-4.1% from 109.50G), `mesh_from` 15.56G (-22.6%).
- `mesh_padded_core` computes each padded voxel's class once (was three times, one per axis) and skips the lantern scan and `water_quads` for chunks with no lantern or water. No toggle: output is identical.
- `bench`: `TERRANE_BENCH_QUICK=1` stops before the build-order phase, so callgrind finishes (the full bench died under valgrind).

## Verified (how)
- callgrind, bench 7 quick, same box: total 109.50G -> 107.17G Ir (-2.1%); `mesh_from` inclusive 20.11G -> 17.77G (-11.6%); `mesh_padded_core` 17.88G -> 15.55G.
- Bench quad counts identical; digests 7 713d3068711b6b1a, 2026 95f1ce610c770752, 1 f85db4b29f84eb34 equal main; terrane_core tests pass (299).

## Not verified
- Wall time (the box is noisy); GPU; PC.

## Next
- Remaining mesh_padded_core self cost ~15G: per-row mask loop, memset of rows/cells. `water_depths` border sampling (2*CS+1 exact surface calls per water chunk) not yet touched.
