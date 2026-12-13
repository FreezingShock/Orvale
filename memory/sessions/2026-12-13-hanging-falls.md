# Hanging valleys and tall waterfalls (13 Dec 2026)

## Made
- `rivernet::hang_lift`, `Seg::hang`, `HANG_AT`: side streams hang over big rivers in the mountains and drop 4-14 blocks.
- `rivernet::sample` keeps banks within 4 blocks of a higher channel (`CHANNEL_KEEP`).
- `terrain::shape` `LAKE_DAM`: a lake rim beside a much lower river stays dry (rim only, `LAKE_DAM_RIM` 0.3).
- `gen::FALL_MAX` 16; tests rivers.rs MAX_FALL 16, water_banks.rs MAX_JUMP 16.

## Verified (and how)
- `cargo test --release -p terrane_core -p orvale_core`: all pass (first run caught `a_lake_is_flat`, seed 1
  (-960, 520): the dam emptied a lake middle; fixed by limiting it to the rim).
- Hanging junctions in a 100x100 node square (scratch test): seed 7 14, seed 2026 11 (first tuning gave 4 and 2).
- `hydromap strips` r 400 (sea/above): 7 0/2, 2026 0/2, 1 1/0, 5578 2/0 - identical to main b756532.
- lod_match land: 657/2559/708 (part 2: 650/2559/708; limits 745/2600/745).
- Callgrind quick bench seed 7: 125.34G vs main 125.66G (flat).
- Headless captures (lavapipe) of three falls: /mnt/project-files/watersheds/pr3-falls/ (seed 7 1457,-1417;
  seed 2026 1534,1112 and 56..80,-502..-512).

## Not verified
- Real GPU look (PC check asked via the coordinator).
- The tallest drops on seeds 7 and 2026 (16-32, e.g. seed 2026 -150,1452; seed 7 766,-886) were already on main:
  two parallel channels at different levels touching. Not touched here.

## Next
- Part 4: lowland meanders, deltas on flat coasts, braided marsh channels.
- Fall curtains are full-width boxes; the side face shows where the hanging stream is narrow. A rock lip or narrowing
  at the brink would read better.
