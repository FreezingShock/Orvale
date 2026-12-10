# Load-speed audit: seed 7 bench view, callgrind (9 Dec 2026)

Status: **measured on the 4-core Linux box, not on the PC.** Instruction counts (Ir) from `valgrind --tool=callgrind`
on `target/release/bench 7` at `3dc96a0` (main). Ir is stable across runs; wall clock on this box swings about 30%.

## Baseline profile (300.9G Ir)

| Share | Function | What it is |
| --- | --- | --- |
| 24.0% | `noise::value` (72.2G) | Value noise. Cheap per call; the cost is the call count from fbm octaves and per-column sampling. |
| 23.2% | `mesh::mesh_padded_opts` self (69.8G) | Bit-mask face finding and AO, then `greedy`. Already bit-parallel; the self time is per-row work. |
| 9.3% | `rivernet::nearest` (28.1G) | Scans every river segment of the cell for each query, after a bbox test. |
| 4.3% | `terrain::offshore` (13.0G) | Coastal distance. |
| 3.0% | `terrain::base_parts` (9.0G) | Terrain base height. |
| 2.6% | `Generator::build` (7.8G) | Column build. |
| 2.5% | `floorf` (7.4G) | Library floor call from float code. |
| 2.4% | `Shared::mesh_from` (7.3G) | Mesh driver, self time. |
| 2.2% | `Terrain::shape` (6.5G) | Surface shape. |
| 2.1% | `Terrain::column_full` (6.4G) | Column sampling. |

`seabed::water_depths` is **not** in the top ten on this view (the 5.6G figure in the coordinator's note is from
an older profile). The next cost targets below come from this table, not from that note.

## Tried and rejected

- **`rivernet::nearest` compact bounding-box array** (a parallel `Vec` of boxes so the scan reads less memory).
  Output identical (core tests pass; digests for seeds 7, 2026 and 1 match). Cost went up: 300.9G to 301.4G, and
  `nearest` 28.1G to 28.6G. Reverted. The cost is the segment count per query, not the memory layout.

## Ranked next targets (untested)

1. **`rivernet::nearest`**: bucket each cell's segments into a small grid, keeping segment index order, so a query
   tests only the segments whose box covers its bucket. Index order keeps ties identical. Expected to cut most of the
   28G if a query usually sees a few segments. Needs a count of segments per query first.
2. **`noise::value` call count**: cache per-column noise results, or lower octave counts where the output does not
   change. Any change to values changes the world, so it needs the digest check (seeds 7, 2026, 1) and a decision.
   `worldgen` is the meadows thread's lane: coordinate before touching `gen.rs` or `placement.rs`.
3. **`mesh_padded_opts` self time**: profile by line (`debug = 1` build) before changing anything. The mesher is the
   blend thread's fringe lane for seams; coordinate first.

## How to reproduce

```sh
cargo build --release -p terrane_core --bin bench
valgrind --tool=callgrind --callgrind-out-file=cg.out target/release/bench 7
callgrind_annotate cg.out | head -60
```

The digest check for any change that must not alter the world:
`cargo run --release -p orvale_core --bin digest` (prints seeds 7, 2026, 1; compare before and after).

## PC numbers

None yet. Nate asked that every perf change carry PC before and after numbers (RTX 3060 Ti, i7-13700). The run spec for
the first real change goes to the coordinator for the "Run pending GPU checks on the PC" queue.

## Result of target 1 (10 Dec 2026): bucket grid for `rivernet::nearest` is slower, rejected

- Tried: each cell keeps an 8 by 8 grid of segment indices (in index order) and `nearest` tests only the bucket under the query.
  Digests for seeds 7, 2026 and 1 matched main, so the output was identical.
- Callgrind on `bench 7`, same machine, both binaries built from the same main (`66e08bd` base, change on top):
  total 334.88G to 336.66G Ir; `nearest` 33.05G to 33.80G. The grid adds per-cell build cost, and the cells hold few
  segments, so the bucket test saves less than the build costs. Reverted; no code change landed.
- Base total is 334.9G, not the 300.9G above: main has moved since 3dc96a0, so do not compare the two totals.
- Next for `nearest`: count calls per column rather than segments per call. The cost is the number of queries, so
  caching the nearest result per column (not per query) is the test to run first.
- `mesh_padded_core` is now the largest self cost (83.2G, 24.8%). Profile it by line with a `debug = 1` build before
  any change (the blend lane owns the fringe code).

## Result of the line profile and the surface memo (10 Dec 2026)

- Debug-info callgrind on `bench 7` (main at 66e08bd): `Terrain::shape` is 45% inclusive (150G), `fbm` 21%,
  `rivernet::nearest` 11%, `terrain::offshore` 3.5%, `mesh_padded_core` 27% inclusive, of which its self time is spread
  over several lines (block.rs, range.rs, cmp.rs). `noise::value` is already inlined and uses a truncating floor, so a
  cut there means fewer calls, not a faster call.
- Landed: `Terrain::surface` keeps a per-thread memo of full surfaces keyed by the bit pattern of (x, z) and the seed,
  as the shore memo already does. A pure function, so output is identical: digests for seeds 7, 2026 and 1 match.
  Callgrind on `bench 7`: 334.88G to 306.26G Ir (-8.5%). Wall clock on the 4-core box: generate 3.12 s to 2.72 s
  (one run each, box swings about 30%).
- Not done: the mesh self time and a PC run. The PC run waits on the coordinator.

## Surface memo: PC result and the toggle (10 Dec 2026)

- PC GPU run of the memo (3 runs each, 24 cores, seed 7): cold all_done 5,963 ms to 6,213 ms, warm 3,220 ms to 3,452 ms (4 to 7% slower). near_done unchanged. The memo cut Ir on the 4-core bench but not wall time on the PC.
- Likely causes, not yet proven: each pool thread has its own memo, so a column generated on one thread is a miss on the next, and the parallel load hits the memo far less than the single-thread bench does; the memo adds about 3 to 4 MB per thread at the cap, which competes for cache with the mesher; and clearing at the cap frees and refills the table. No locks are involved (thread_local).
- Now behind `TERRANE_SURFACE_MEMO=1`, off by default. Digests for seeds 7, 2026 and 1 are identical with the toggle off and on.
- To settle it: a PC pair with `TERRANE_SURFACE_MEMO` unset and set, three runs each, and a per-thread hit count if the number is still in doubt.
