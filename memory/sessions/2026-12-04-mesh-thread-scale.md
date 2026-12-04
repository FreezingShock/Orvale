# Mesh threads scale with the machine; parbench splits prepare from mesh

## Made
- `mesher::threads()`: logical cores less two, clamped to 1..16 (was 1..6). `TERRANE_MESH_THREADS=<n>` overrides it for measuring.
- `mesher::batch_size(threads)`: at least 32, and 8 chunks per thread. `worker.rs` uses it, so the batch grows with the threads.
- `parbench` (terrane_core bin): default thread list 1,2,4,6,8,12,16,24. Prints the total time, the prepare part (reads and generation)
  and the mesh part, a warm-cache run, and the batch size for each count. Still checks every run gives the same faces.

## Verified
- `cargo test --release -p terrane_core` (117 unit tests and the integration tests) and `-p terrane_app` (60) pass. `cargo fmt --all -- --check` clean.
- Four-core Linux box, seed 7, 2,744 chunks (main reverted the LOD crossfade, so the view is smaller than the earlier 3,056):
  1 thread 2.73 s (prepare 1.75, mesh 0.99); 2 threads 1.41 s (x1.94); 4 threads 0.81 s (x3.39). Warm 1.03 s to 0.31 s.
  Prepare and mesh each scale about 3.3 to 3.6x, so no serial stage blocks at four threads.

## Not verified
- Thread counts above four were not measured here. The cap of 16 is a reading, not a result. The PC (24 logical cores)
  should run `parbench 7 1,2,4,6,8,12,16,22` to set it.
- Not pushed. The branch needs a force-with-lease over the merged #147 commit (see Next).

## Next
- Overlap prepare of batch k+1 with the mesh of batch k, only if the PC run shows idle threads at batch ends.
- Warm loads: the cache is still read one chunk at a time in `prepare`.
