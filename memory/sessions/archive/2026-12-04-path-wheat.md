# Path drops wheat: audit of drops and wheat on roads

## Made
- Audit of every block's drop (`gameplay::loot::material_for_block`). Each placeable block drops itself, trunks give
  their log, leaves give a sapling or nothing, air and water give nothing. Test: `every_block_drops_its_own_family_of_item`.
  Also `a_path_drops_a_path_and_never_wheat`. The drop table was correct for paths. The wheat came from a wheat block
  standing on the road, not from the drop.
- Live bug on main (found by a new scan): the south-west flower bed in `village.rs` put wheat on road cells at
  (-16, 1, 14) on seeds 7 and 2026. Its wheat rule now skips road cells (`surface(dx, dz) == Path`). Roses are unchanged.
- `crates/orvale/tests/path_wheat.rs`: scans the spawn village on seeds 1, 2, 7 and 2026 and fails on any wheat above a
  path. Regression guard for this bug.

## Verified
- `cargo test --release -p orvale`: all pass (205). Includes the new scan and the village tests.
- `cargo test --release -p terrane_core --test boundaries`: passes.
- `cargo fmt --all -- --check`: clean.

## Not verified
- Not seen running. Nate's report (wheat on a broken road) was not reproduced in a window.
- The village content changed for the cells the old wheat rule put on roads, so the village digests for seeds 7, 2026 and 1
  may change. Not re-measured here.
- The #255 fix (planter and south-east/south-west roads) is on main. This fix adds the south-west flower bed, which #255 did not cover.
