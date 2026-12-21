# Generation: one thread per column stack

## Made
- `World::prepare` hands generation out one column stack per thread (chunks with the same lod, x, z), largest stacks
  first, and puts the results back in order. `TERRANE_PREP_GROUP=off` is the old chunk-by-chunk hand-out.

## Verified (and how)
- PC (Nate's, 13 Dec, main 2a0862e1): spawn at view 12 cleared in 13.0 s on 4 threads, 10.5 s on 8, 13.4 s on 16 (auto);
  peak working set 939 / 1219 / 2082 MB. parbench x factor 3.07 (4), 4.82 (8), 5.46 (16), 5.20 (22).
- Cloud box parbench (seed 7, local counter on `Generator::columns` misses, not committed): column sets built
  964 / 1,032 / 1,109 / 1,365 at 1 / 4 / 8 / 16 threads before, 964 at every count after. Total 4.11 -> 3.54 s at 8
  threads, 4.63 -> 3.99 s at 16. Same faces (parbench asserts them).
- `cargo test --release -p terrane_core` (363) and `-p terrane_app --lib` (387).

## Not verified
- On the PC. Whether 16 threads beat 8 once the stacks are grouped is the open question for the thread cap.

## Next
- PC: parbench 1,4,8,16,22 and spawn at view 12 with TERRANE_MESH_THREADS=8 and auto, both with and without
  TERRANE_PREP_GROUP=off. If 8 still wins, lower `mesher::MAX_THREADS` to 8 (also saves ~860 MB at load).
