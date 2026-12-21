# 2026-12-17 Fix sheer underwater walls on ocean shores

## Made
- Cause: the low-ground relief in `terrain::base_parts` did `h = (h + dip).max(sea + 1.0)`, which lifted every column
  with raw height above sea-1 to 48. The ocean side stayed at its raw height, so `sea_drop` turned a 1-2 block raw
  step into a 5-block wall (seed 738 at -289,124: floor 42 beside beach 47).
- Fix: `h = (h + dip).max(h.min(sea + 1.0))`. The dip can only lower ground, never below sea+1, never raise it.
- Effect: ocean shore walls (4+ block step between neighbours, coarse height, 1200x1200 around origin) seed 738
  1957 -> 3, seed 1 2617 -> 7, seed 7 -> 4, seed 2026 -> 0. The coast moves inland by a few blocks in places.

## Verified
- `cargo test --release -p terrane_core`: all pass. `bench 738` (cloud box wall clock): unchanged within noise.
- Headless captures before/after at seed 738, -300,124: /mnt/project-files/shore-wall/ (top before, bottom after).

## Not verified
- Real GPU look. Mac/Windows builds (CI). Remaining river/lake channel steps were left alone (by design).

## Next
- Check the coast on the PC GPU run at seed 738.
