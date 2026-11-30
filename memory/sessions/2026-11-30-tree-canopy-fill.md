# Tree canopy fill at levels 1 and 2

## Made
- `crates/terrane_core/src/gen.rs` `plant_trees`: after the leaves-win pass, wood cells with leaves on at least three
  of six sides become leaf (coarse levels only). Decision: `memory/decisions/2026-11-30-canopy-fill-wood-inside-leaves.md`.
- `cargo fmt` clean.

## Verified
- `cargo test --release -p terrane_core`: all suites pass.
- `cargo build --release -p terrane_core --bins` (after a forced rebuild, since an earlier run reused a stale binary).
  `treesheet` seed 7, level 1 forest: the dark spots inside the canopy top are mostly gone. Canopy-base trunk stubs
  and birch stubs remain. Level 0 unchanged.
- Probe (temporary, not committed), seeds 7, 42, 2026, levels 0 to 2. Wood cells at level 1 and 2 for seed 7: 4820 and
  2441 before this change, 4641 and 2156 after. Leaf cells 7531 and 11781 before, 7540 and 11834 after.
- Bench, seed 7: generate 7.10 s, mesh 9.49 s (previous run 7.07 s and 9.46 s, noise).

## Not verified
- Not seen running in the game. No GPU here. The PC should capture `far_view`.
- Not tried a threshold of 4 in the final version: at 4 the level 1 canopy still had more spots.

## Next
1. Nathan decides how trunks under a crown should look (hide the base, or keep the trunk visible).
2. Birch stubs at the edge: a paler or darker trunk colour at coarse levels, if Nathan wants them to read as canopy.
