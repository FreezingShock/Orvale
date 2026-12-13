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

## Follow-up (same day)
- Landed a per-thread memo in `Terrain::surface` (surface keyed by the bits of x, z and the seed). Digests for seeds 7, 2026 and 1 identical. Core tests pass. Callgrind on `bench 7`: 334.88G to 306.26G Ir (-8.5%). Generate on the box 3.12 s to 2.72 s (one run each).
- Debug-info profile: `Terrain::shape` 45% inclusive, `fbm` 21%, `mesh_padded_core` 27%.
- `cargo fmt --all` also reformatted `orvale_launcher/src/main.rs` and `gen.rs` on main; reverted those two files to keep this PR small. Main is not fmt-clean there; fix in its own PR.
- Still not verified on the PC. Launch-to-playable time not measured.
