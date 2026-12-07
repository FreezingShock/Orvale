# 2026-12-07 river fluid

## Made
- `fluid.rs`: water with air or flowing water under it pours down instead of spreading; falling water landing in
  water does not spread (decision 2026-12-07-fluid-pours-down.md).
- `gen.rs`: falls are 8s with a 7 on top (what the rule settles to). `terrain::seal_bank`: a dry level-0 bank beside
  higher water is raised to that water's top (`height` and `low`); the generator and `Terrain::column` both apply
  it, so `Terrain::column` still matches the generated column (`tests/ocean.rs` seam check).
- `tests/river_fluid.rs`: `a_loaded_river_is_already_settled` no longer ignored. `tests/fluid.rs` updated for the
  pour-down rule.

## Verified (and how)
- The river_fluid test: seed 7 went from 848 changed cells to 0; seeds 7 and 2026 pass.
- Wider scratch check (not committed): 12 falls on seeds 7, 2026, 1, 99, 12345, 3 x 3 chunks each, 0 cells changed.
- `cargo test --release -p terrane_core` and `-p orvale_core` pass.
- Cold gen of the seed-7 view (callgrind): 32.25G to 32.28G instructions (+0.1%).

## Not verified
- Not seen on a GPU. Falls are a little taller at the lip (amount 7 instead of 4); raised banks are 1 to 2 blocks.
- In-game pour behaviour (bucket-free: edits only) not played.

## Next
- Trees under a raised bank column use the unraised height, so a trunk can start 1 to 2 blocks inside the bank there.
