# 2026-12-11 Mesh class pass, run reuse (thread "Cut chunk meshing cost")

## Made
- The per-voxel class pass in `mesh_padded_core` reuses the previous block's class, lantern and water answers while the block repeats. Output identical.

## Verified (how)
- callgrind, bench 7 quick: total 109.50G (before #1035) to 104.98G Ir (-4.1%); `mesh_from` inclusive 20.11G to 15.56G (-22.6%). Bench quad counts identical; digests equal main; terrane_core tests pass.
- Measured on the cloud box only; `water_depths`/`Terrain::surface` is 1.2% of total, so left alone.

## Not verified
- Wall time, GPU, PC.

## Next
- Remaining `mesh_padded_core` ~13.3G: row mask loop, memset of rows and cells, `ao`. Slab and prop registries are runtime atomics, so no static class table.
