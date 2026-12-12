# Graded rivers and carved valleys (12 Dec 2026)

Part 2 of the watershed overhaul (thread "Generate realistic rivers, watersheds and coasts"). Decision:
`memory/decisions/2026/2026-12-12-graded-valleys.md`.

## Made
- `rivernet`: priority-flood pit spill (`spill`, `pit_block`, `jumpers` so acc counts pits that jump in), fill or
  breach (`BREACH_MAX`, `LAKE_CHANCE`, `LAKE_FREEBOARD`), graded levels from the sea (`graded_level`, `SLOPE_K`,
  `Site::cap`), dry gullies from acc 4, streams from 12, `wet()` (a stream is wet only if the river below is), stepped
  pools and falls (`seg_level`, `FALL_STEP` 6), valley floors (`sample` returns cuts and the lowest floor), lakes sized
  by the flood. `sample` skips segments by a distance bound and per-tile lists (`TILE`), two passes nearest first.
- `landform::carve_valley`, `river_under` (floor only looked for under `h + VALLEY_ROUND`), no mountain fade,
  `RIVER_SPAN` to 260. `terrain`: `TERRANE_VALLEYS=off`, lake rim fully raised by `LAKE_RIM_FULL`, no lakes within
  170 of the origin, `MERGE_PAST` (ground between two close channels at one level sinks), a flush bar at a channel
  edge sinks, `seal_bank` sinks a dry column with the same water on two opposite sides.
- `gen`: the sky exit checks trees within reach on higher ground (`tree_reaches`, levels 0 to 2 only); a valley wall
  next to a chunk let a crown lean into a chunk the exit had called empty.
- `hydromap` modes `stats` and `probe`; `HYDRO_LIST=1` lists strip positions.

## Verified (and how)
- `cargo test --release -p terrane_core`: all pass. Tests moved: `rivers.rs` and `water_banks.rs` allow falls up to 8
  (`add_falls`), `water_banks.rs` counts low banks beside falls (share under 0.4%), `lod_match.rs` seed 2026 land limit
  2600 to 3400 and water counted in its own limit.
- `hydromap stats`: river nodes reaching the sea, seed 7 94%, 2026 100%, 1 95% (main 27 to 47%).
- `hydromap strips` r 400 (sea / above), main then this: 7 2/1 to 0/2, 2026 4/0 to 0/2, 1 6/0 to 1/0, 5578 9/0 to 2/0.
- Callgrind `bench 7`: whole run 359.16G to 406.48G (+13%); quick 107.32G to 123.13G (+15%).
- Maps and ground captures (lavapipe): `/mnt/project-files/watersheds/pr2-valleys/`.

## Not verified
- No GPU run yet. Captures are software rendered. Seed 2026 mountain LOD seams not looked at on a GPU.
- Above-sea water 1 deep is 12% of river and lake columns on seed 7 (channel edges); the rule allows it at the edge only.

## Next
- PR 3: hanging side valleys and 4 to 15 block falls (falls are capped at 8 by `add_falls`).
- PR 4: meanders on flat low stretches, deltas on flat coasts, braided marsh channels.
- Perf: `rivernet::sample` is most of the +13%; a coarse floor grid could cut it.

## Player notes
- Rivers now run from the mountains to the sea in a branching network, in valleys cut into the land: deep with walkable
  sides in the mountains, steep gorges in dry country, open valleys in the lowlands. Old worlds change.
