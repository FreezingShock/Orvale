# 2026-12-16 Grower farming, part 3

## Made
- A Grower whose own bin has no barrel within 12 blocks now uses the nearest barrel within 40 blocks and works the crops round it, so house Growers farm the village plots with the new barrels (#1477).

## Verified
- `cargo test -p orvale_core --lib villagers` (38 pass, one new).

## Not verified
- Not seen in the real village; I did not run the game. The farm yards' bin may be claimed by a Grower anyway.

## Next
- Barrel-backed trade stock; fetch bone meal with empty hands; capture preset and a GPU check.
