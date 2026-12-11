# Tris counter after the leaf-range trim (11 Dec 2026)

## Made
- pool::leaf_count mirrors gpu_cull.wgsl's trim on the CPU. Pool::triangles (frame log tris, F3) counts it, and the
  CPU draw path (Metal / no indirect) now trims too, so the Mac gets the #989 saving.
- CARD_RANGE / INNER_RANGE constants in gpu_cull.rs (keep equal to the WGSL ones).

## Verified
- Builds; terrane_app lib tests pass.

## Not verified
- PC frame log showing lower tris with trim on; Mac run of the CPU-path trim.
