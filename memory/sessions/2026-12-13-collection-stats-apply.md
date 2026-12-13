# 13 Dec 2026: collection stat rewards apply

## Made
- `stats::collection_stats` adds every claimed milestone's Health, Intelligence, Chop Power, Wood Yield, Sapling Luck, Crop Yield, Harvest Speed, Seed Luck and Catch Luck to `stats::totals` (Foraging and Farming Fortune, Fishing Speed). Mining's four stats still go through `pipeline::mining_mods` only, so nothing counts twice.
- Test: 400 oak logs gives +5 Health and +3 Chop Power.

## Verified
- `cargo test -p orvale_core`, headless Linux.

## Not verified
- Balance: the +5 Health at milestone 1 now really applies to every item (about 75 items, so up to +375 Health with all found). Never seen in game on a GPU. Nate may want to lower it.

## Next
- Per-source breakdown in the stat tooltips has no "Collections" line yet (Source enum).
