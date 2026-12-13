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

## Later the same day (retro, 10 Dec)
- Merged: #801 (noise inline, -0.56%), #805 (lake_allowed memo, -0.63%), #811 (TERRANE_FAST_HILLS, default off, -0.93% in fast mode; capture pair in project files), #816 (TERRANE_LOAD_LOG), #818 (bench split by stage).
- Real-time bench, one thread: columns are the largest stage at levels 1 to 4 (0.66 to 1.70 ms per chunk); mesh 0.38 to 0.62 ms.
- Dropped: lazy palette noise in column_full (no Ir change).
- Load work now belongs to the "Cut world load time" thread. PC runs for the load log and stream log were queued by the coordinator; their result has not been recorded here.
- Lessons recorded in docs/pitfalls (engine-world-lod-player.md, worldgen.md).
