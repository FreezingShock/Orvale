# Session: load speed (9 Dec 2026)

## Made
- Callgrind profile of the seed 7 bench view on main 3dc96a0: 300.9G Ir. Ranked targets in docs/audits/AUDIT_LOAD_2026-12-09.md.
- Tried a compact bounding-box array in `rivernet::nearest`. Output identical, but Ir went up (300.9G to 301.4G). Reverted; no code change landed.

## Verified (and how)
- Profile: `valgrind --tool=callgrind` on `target/release/bench 7`, two runs (baseline and after the rejected change).
- `cargo test --release -p terrane_core` passed on the rejected change (before revert). Not re-run on the docs-only PR.

## Not verified
- No PC run. No wall-clock numbers. The coordinator's water_depths 5.6G figure did not appear in this profile.

## Next
- Count segments per `rivernet::nearest` query, then try a per-cell bucket grid that keeps index order (ties identical).
- Coordinate with the meadows thread before any change to `noise::value` call count or `gen.rs`.
- Profile `mesh_padded_opts` by line before changing it (blend thread owns the fringe code).
