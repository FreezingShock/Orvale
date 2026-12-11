# Shore ring from neighbour sets (11 Dec 2026)

## Made
- `TERRANE_RING_FROM_CACHE=1` (off by default): `Generator::columns` reads each outer sample (the 1-block height ring and
  the 7-block shore ring) from a neighbour set's cached surfaces when that neighbour is already built. Audit finding
  `docs/audits/AUDIT_WORLDGEN_2026-12-11.md` #1. Each set's own 32 x 32 surfaces are kept (cap 512 sets, about 10 MB),
  only with the toggle on.
- Test `ring_samples_from_neighbours_match_fresh_samples`: seeds 7 and 2026, levels 0 to 2, two sets each.
- `docs/REFERENCE.md` row for the toggle.

## Verified (and how)
- Digests for seeds 7, 2026, 1 identical with the toggle off and on, and equal to main (`713d3068711b6b1a`,
  `95f1ce610c770752`, `f85db4b29f84eb34`).
- Callgrind `bench 7` (4-core Linux): main 372.4G Ir; toggle on 360.1G (-3.3%); with a 2048-set cap 359.3G (no better, so
  512 stays). `Terrain::shape` calls from `columns`: 11.0M to 9.88M. The bench starts a fresh world for each build order,
  so few neighbours are cached when a set is built; the hit rate in the game is not known.
- `cargo test --release -p terrane_core --lib ring_cache_tests` passes; clippy on `terrane_core` adds no warning.

## Not verified
- PC load time. The per-thread surface memo cut Ir and still lost 4 to 7% on the PC, so this stays off until a PC A/B:
  cold and warm `all_done`, 3 runs a side, `TERRANE_LOAD_LOG=1`, toggle unset and `=1`.

## Next
- PC A/B through the queue. Turn on only if it wins there.
