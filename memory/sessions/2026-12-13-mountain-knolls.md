# Mountain knolls (13 Dec 2026)

## Made
- `terrain::mountain_knoll` + `Terrain::shape`: knolls on high mountain ground after the valley carve, toggle
  `TERRANE_MOUNTAIN_KNOLLS=off`. Clear of channels (`KNOLL_CLEAR` 4, full by 16), trails and the spawn plaza.
- `gencache::WORLD_TOGGLES`: TERRANE_MOUNTAIN_KNOLLS, TERRANE_RIVER_CAP, TERRANE_RIVER_SHAPES, TERRANE_VALLEYS are now
  part of the generator version, so the app never serves one side's cached columns to the other.
- Deltas need open sea (`rivernet::open_sea`, toggle `TERRANE_DELTA_OPEN=off`): the coordinator's PC look saw a round
  lagoon with two outlets near seed 7 -262,760. Cause: the delta at -581,940 fanned into a sea-level pond in low
  ground (coarse 40 under the sea, no ocean near). Deltas per 3.2 km square: seed 7 3 -> 1, 2026 6 -> 5, 1 2 -> 1; the
  sea deltas are unchanged in captures. The thing at -262,760 itself is a confluence pool, not a delta.
- WORLDGEN.md entry, PITFALLS line on toggles and the gen cache.

## Verified (and how)
- `cargo test --release -p terrane_core -p orvale_core`: all pass (trail grade test failed with knolls in the base
  height, which is why they moved).
- lod_match land (sum_abs - under_sea): seed 7 619, seed 2026 2806 (limit 2850), seed 1 641.
- Headless captures seed 7 (walls_air, walls_low, bowl_e) with `TERRANE_NO_GEN_CACHE=1`, on vs off: mean pixel diff
  14-24; the bowl's even rings break into knolls. /mnt/project-files/watersheds/knolls/.
- Bench quick (4-core cloud box, seed 7, wall time, measured, noisy): off 5.12-5.39 s, on 5.23-6.49 s (median about
  +4%); solid quads +2.6% (rougher ground).

## Not verified
- Rivers that end in sea-level ponds in low ground are still there (base terrain: any ground under 47 is sea).
- GPU look on the PC; PC load bench on vs off.
- Earlier same-day knoll captures (amplitude 9 "no change") were taken through the gen cache and are void.

## Next
- Nate's look: does the bowl read as natural now; amplitude (MOUNTAIN_KNOLLS 20) up or down.
