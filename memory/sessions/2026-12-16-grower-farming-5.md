# Growers reach the farm (16 Dec)

## Made
- Real cause of the PC FAIL (`barrel_min wheat 1 got 0`, Grower beside ripe wheat, `no_path` rising): found by building the real seed-7 chunks in a test. A road waymark cairn (3-high cobble/stone) stood on the cell straight outside the south-east plot's gate, so the gate was walled off. `village::waymark` now skips the two cells in front of every crop gate (`in_front_of_a_gate`).
- The north and south crop rows sit behind a 1-wide water channel; villagers cannot cross water. `sim::path_over`: when no walk reaches a crop, stand two blocks away over the open channel (no fence between) and cut across it. Work starts within `TEND_REACH` 3.0 blocks.
- `path::find_with` (own node budget); the Grower state line's `last_fail` now says whether a 60000-cell search would have found the way.
- Test `tests/village_farm_paths_real.rs`: 55 of 55 crops of the SE plot reachable from the house bin (0 of 55 before).

## Verified
- cargo test -p orvale_core -p orvale_game and the boundary guard pass. Real-chunk path test passes.

## Not verified
- Not seen running: the Linux software renderer is too slow to reach a harvest. Needs the PC run of grower_harvest.input (TERRANE_GROWER_RIPE=1, seed 7).
- Only the SE plot and seed 7 are covered by the real-chunk test.

## Next
- PC run; fetch bone meal with empty hands; look check of the new trade rows.
