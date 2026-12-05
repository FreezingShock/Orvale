# Bit-mask face finding in the mesher (bit-identical)

Branch `claude/mesh-mask-faces`, from main 7a5296f.

## Changed
- `mesh.rs`: `mesh_padded_opts` finds faces with bit masks over whole rows instead of testing every voxel three times. `class_rows` builds, for each axis, one row per line of voxels with a bit per cell for each class (air, water, glass, leaf, solid). Face rules are bit operations on those rows, including the inner-leaf test (two cells out, as before). Each face cell is written only where a face exists. `greedy` and the output order are unchanged. Lanterns are collected in the same order.
- `mesh.rs` test: glass is never a leaf (the class order relies on it).
- The `#[inline]` on `noise::value` from #162 is removed again. The PC's same-commit run showed #162 flat to slightly slower, so the inline was the piece with the least structural case for keeping it.

## Verified
- Digests (FNV-1a over every chunk's blocks and every mesh quad, in order) match main 7a5296f for seeds 7, 2026 and 1, both with inner leaves off and on.
- `cargo test -p terrane_core` passes. `cargo fmt --check` clean. Clippy clean on touched files.
- Timing on this 4-core sandbox, `parbench 7 1,4`, 3 alternating runs. Mesh time at 1 thread: 1.12 s and 1.14 s on main, 1.02 s and 1.01 s on this branch (about 10%). Totals are within noise. At 4 threads, mesh is within noise.
- Not verified: the PC's 16 and 22-thread numbers. The PC is the judge for this change.

## Not done
- `greedy` still scans every cell of every slice. A bitmask greedy merge is the next step if the PC shows the mesh pass still dominates.
- The face-count change on main (1,040,447 to 1,182,247 for seed 7) came from #150 (AO keys split merged faces). That is intended, not from this change.
