# 2026-12-13 Recipe viewer reach test

## Made
Two tests in `hub/viewer.rs`: every recipe in `recipe::all()` shows on its output's Made tab (creative, none hidden) and on every ingredient's Used tab.

## Verified
`cargo test -p orvale_core --lib viewer`: 13 pass. No gaps found on main at c97979e, so every item added today with a recipe is reachable.

## Not verified
Seen in the game on a GPU. Items with no recipe (drops such as hide, antler) have no Made entry by design. Open PRs 1305, 1308, 1298, 1294 not covered until merged.

## Next
Re-run after those PRs merge.
