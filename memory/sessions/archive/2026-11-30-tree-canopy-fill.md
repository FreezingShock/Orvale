# Tree canopy fill at levels 1 and 2

## Made
- `crates/terrane_core/src/gen.rs` `plant_trees`: after the leaves-win pass, wood cells with leaves on enough sides
  become leaf (three for trunk wood, two for birch). Coarse levels only.
  Decision: `memory/decisions/2026/2026-11-30-canopy-fill-wood-inside-leaves.md`.
- `cargo fmt` clean.

## Verified
- `cargo test --release -p terrane_core`: all 13 suites pass.
- Forced rebuild of the tools, then `treesheet` seed 7. Level 1 forest: dark spots inside the canopy top mostly gone.
  Trunk bases below the crown remain (by design). A few pale birch stubs at the edge remain.
- Probe (temporary, not committed), seed 7 level 1 and 2 wood cells: 4820 and 2441 before the canopy work,
  4462 and 1893 now. Leaf cells 7531 and 11781 before, 7564 and 11899 now.
- Bench, seed 7: generate 7.10 s, mesh 9.49 s (earlier runs 7.07 s and 9.46 s, noise).

## Not verified
- Not seen running in the game. No GPU here. The PC should capture `far_view`.

## Next
1. Check this against the leaves PR (leaf_* blocks) once it merges: the leaf test is "not wood and not air", so the new
   blocks should count, but confirm on a render.
2. Nathan decides on the remaining birch stubs.
