# 2026-12-04: a worker pool for par_map (threads that outlive one call)

Thread: "Use more threads when loading" (coordinator request: a persistent worker pool, std only).

## Made
- `par::par_map` (same signature) now hands items to long-lived workers instead of starting threads for each call.
  The first call that needs threads starts them; the pool grows to the most any call asked for and workers never exit.
- The only `unsafe`: the item closure's lifetime is erased so the shared job can point at it. The calling
  `par_map` waits until every worker it sent the job to has counted itself finished, and a worker reads the pointer
  only before that. Item panics are caught on the worker and resumed on the caller after the other items ran.
- A `par_map` called from a worker runs inline (it would otherwise wait for workers that may be busy with it).

## Verified
- `cargo test --release -p terrane_core`: 231 tests pass, including five new `par` tests (order, empty input, panic
  propagation then reuse, nested call, several callers at once).
- World digests for seeds 7, 2026 and 1 unchanged (35402dc914b209fc, 344c664462579be9, b8f13eca0153ca6a).
- `cargo check --release -p terrane_app --no-default-features` compiles.
- Per-call overhead, a microbench on the 4-core cloud VM (176 trivial items, same code otherwise, built with `rustc -O`):
  spawn per call 97 µs at 4 threads and 683 µs at 22; pool 43 µs and 173 µs.
- `parbench 7 1,2,4,8,16,22` (4-core VM): within run-to-run noise of the spawn-per-call build (total about 0.9 s at
  4 threads and above, noise about 10 percent). Expected saving is about 20 ms per 3,056-chunk load at 22 threads,
  which this box cannot resolve.

## Not verified
- Any gain on the PC (24 logical cores, where Windows thread starts cost more) or the Mac. The Mac thread runs
  `parbench 1,2,4,6,8,12,16,22` on main once this merges.
- Warm loads are still about 0.05 s of serial work on the world thread (cache reads, column set decode). The pool
  does not change that; see Next.

## Next
- Overlap the prepare of batch k+1 with the mesh of batch k. This is the larger remaining gap at high core counts,
  and it needs `World` split so one batch can be read while another is prepared.
- Move the warm column-set decode onto the pool, now that starting threads is cheap. Measure first.
