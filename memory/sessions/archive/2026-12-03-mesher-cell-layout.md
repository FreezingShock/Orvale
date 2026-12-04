# Mesher: one cell per face position, stride indexing

Date: 2026-12-03. Branch: claude/mesher-cell-layout. File: crates/terrane_core/src/mesh.rs.

## Made

- `mesh_padded_opts` computes each voxel's padded index from per-axis strides (`x + y*P*P + z*P`) instead of
  rebuilding a coordinate array and calling `pidx` for the voxel and both neighbours.
- The eight per-layer mask arrays (solid, leaf, inner leaf and glass, each for +d and -d) are now one array of
  8-byte cells. Each voxel builds its cell and writes it with one store, so air and water voxels no longer write
  eight zero bytes. Greedy reads and clears one byte of the cell for each layer.
- The inner-leaf "two cells out" test keeps the old meaning, using explicit padded-edge checks in place of the
  closure.
- Layer constants `LAYER_SOLID`, `LAYER_LEAF`, `LAYER_INNER`, `LAYER_GLASS` sit beside `WATER`.

Output is unchanged: quads, cutout, inner, glass, faces and water lists are identical for the same input.

## Verified

- Fingerprint (`/tmp/claude/fp`, 5 seeds, 2 camera positions, blocks and every mesh list): `53376610f188cb75`,
  same as before the change.
- `cargo test --release --workspace`: 177 passed, 0 failed.
- `cargo clippy --release -p terrane_core --all-targets`: 0 warnings. `rustfmt --check` clean on `mesh.rs`.
- Mesh driver (generate and mesh 2744 chunks, seed 7), wall clock: HEAD 3.73 to 4.43 s (3.95 s median, 4 runs);
  this change 2.79 to 2.99 s (2.85 s median, 4 runs). Generation alone takes about 1.8 s in both, so the mesh share
  fell from about 2.1 s to about 1.05 s.
- Bench, seed 7, 2744 chunks, `mesh_seams` (world, as the app runs it): HEAD 4.33 s and 3.92 s; this change 3.03 s
  and 3.00 s. Generation in the bench varies from 1.7 to 2.2 s between runs in both trees.
- Callgrind on the mesh driver, instructions: `mesh_padded_opts` itself 12.79 G to 9.45 G (-26%); total 42.3 G to
  39.8 G (-6%). The wall-clock gain is larger than the instruction gain, so the change also cut memory traffic
  (fewer stores and less bounds-checking), not only arithmetic.

## Not verified

- Windows and macOS builds: CI runs them.
- Not seen running: output is identical, so no capture preset was run.

## Not done

- `greedy` still scans all 1024 cells for each layer that has faces. It is about 3% of mesh instructions.
- The water pass (`water_quads`, `corner_counts`) is not changed.

## Next

- Profile the water pass if mesh time matters again. Chunk cache: `mesh.rs` is not in `gencache::SOURCES`, so this
  change does not clear the PC's chunk cache.
