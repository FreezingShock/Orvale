# Session: load speed, rivernet bucket grid (10 Dec 2026)

## Made
- Tried an 8 by 8 bucket grid for `rivernet::nearest`. It was slower (nearest 33.05G to 33.80G Ir; total 334.88G to 336.66G) and was reverted. No code change lands from it.
- Added the result and the next targets to docs/audits/AUDIT_LOAD_2026-12-09.md.

## Verified (and how)
- Digests (`cargo run --release -p orvale_core --bin digest`) for seeds 7, 2026 and 1 matched main before and after the grid, so the grid's output was identical.
- Callgrind (`valgrind --tool=callgrind`) on `bench 7`: two binaries built from the same main, with and without the grid. Both ran on the 4-core cloud box.
- Bench wall clock on this box: 24.9 s for the bench run (single run, not repeated).

## Not verified
- No PC run. No wall-clock number on the PC.
- The current main's profile differs from the 9 Dec audit (total 334.9G, not 300.9G), so the audit's ranking is only partly current.

## Next
- Count nearest() calls per column; try caching the result per column.
- Profile mesh_padded_core by line with `debug = 1`, then decide. Coordinate with the blend thread (mesh fringe lane).
- noise::value (about a quarter of the cost in the 9 Dec profile) needs a decision: any value change needs the digest check and a coordinator call with the meadows thread.
