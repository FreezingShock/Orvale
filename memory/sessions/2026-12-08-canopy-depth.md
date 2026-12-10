# 2026-12-08 Canopy shows three leaf layers

## Made
- `mesh.rs`: the inner-leaf test looks three cells out instead of two, so the second and third layers keep inner faces. Test `inner_leaf_faces_only_with_the_option` now expects 3 x 4 x 9.

## Verified (and how)
- `cargo test --release -p terrane_core`: 252 passed. `bench -- 7`: all quads +2.7% (inner +36%), vertices +2.7%.
- `leaves_forest_edge` script headless, before and after: `/mnt/project-files/render-audit/canopy_depth_before_after.png`. The difference is slight in a close shot (kind 2 faces are shaded darker, and the holes show them only where the outer layer has gaps).

## Not verified
- Real GPU look and frame cost. Chunk edges: rows past the one-cell padding count as air, so a chunk border may keep a few extra inner faces.

## Next
- PC run of leaves_forest_edge on this change.
