# Loading and mesh speed: wrap-up with PC numbers

Thread covered load speed on the mesh and noise path. Start: main 4b16575. End: main 26a7f55.

## Shipped
- #162 (merged): chunk decode without per-block division, water faces check exposure before corner counts, `value` inline. PC same-commit check (aa6aae2^ to aa6aae2; threads 1, 4, 8, 22, seconds): 2.103 to 2.167, 0.599 to 0.618, 0.349 to 0.369, 0.253 to 0.260. No gain, slightly slower. The inline was the likely cause, and #168 removed it.
- #168 (merged): mesh faces found with bit masks per row, output identical. PC: 6 to 9% faster in total at every thread count, faces identical. 22 threads 0.248/0.255 to 0.230/0.232.
- #171 (merged): greedy merge visits only set cells, via a per-row occupancy mask. PC: mesh about 10% faster, total 3 to 4% faster, faces identical. 22 threads 0.227/0.233 to 0.220/0.224.

## Not shipped
- Batched noise (`value8`, `fbm8`, `base_parts8`, eight-point column grid). Bit-identical, but PC: flat at 1 and 4 threads, 12% slower in total and 15% slower in prepare at 16 and 22 threads (22 threads 0.224 to 0.25). Dropped.
- Shared height borders between neighbouring column footprints. Measured: 4.27M height calls for 3.82M unique points on seed 7 (about 10.5% repeats), worth roughly 3% of total. Not built.

## Findings
- Face count on main changed from 1,040,447 to 1,182,247 (seed 7) in #150 (smooth lighting). Per-face AO keys stop adjacent faces merging. Intended.
- Prepare is about 70% of the total and is noise-bound. Cost is spread over the hash, the floor step and the interpolation, with no single hot line.

## Open
- Remote branch `claude/noise-batch` (commit a2b554d) still exists. Unmerged. Deleting it was refused in this session (git push hung up; the GitHub API returned 403). Safe to delete by hand.
