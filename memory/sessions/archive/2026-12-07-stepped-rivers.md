# 7 Dec 2026: rivers and lakes above the sea

## Made
- Water level per column (`Column.water`, `Surface.water`, `Terrain::surface`); generation, level-1 and coarser LOD,
  seabed depth and props, plants, trees, sand and the shore search all read it instead of `SEA`.
- `terrain.rs`: `envelope`, `level_at`, `river_level`, `lake_level`, `lake_allowed`, `water_top`, `WATER_STEP`.
  Lakes moved from `base_parts` into `shape`.
- `landform.rs`: `RiverCut` carries `depth` and the middle-line point `centre`; `carve_river` carves under a level;
  `lake` returns the basin (`Lake`) and takes an `allowed` test.
- `gen.rs`: `Column.fall` and `add_falls` (flowing water at each step, level 0). Level 1 now uses the four exact
  samples it already took for its mean for `low` too (the old second pass called `height` again near the sea).
- Gen cache: format 3, columns 22 bytes. `plan.rs`: trail steps must be dry at their middle.
- Tests: new `tests/rivers.rs`; `lod_match` limits (centre 6377/22462/6389, mean 5429/16772/5401); `water_levels`
  skips canopy cells; `ocean` slope test skips lake shores.

## Verified (and how)
- `cargo test --release -p terrane_core`, `-p orvale_core`, `-p terrane_app --no-default-features`: all pass (Linux).
- Maps (scratch tool) on seeds 7, 2026, 1: no water face over 2 blocks; falls cross the channel.
- Headless captures (lavapipe, seed 7): a river at 49 to 55 with seagrass, an aerial of a stepped river into a lake,
  a hill river with a trail ford. In /mnt/project-files/worldgen/rivers/.

## Not verified
- No GPU run. The flowing-water falls' look is seen only in the headless capture.
- Breaking a bank beside a river above the sea should start the fluid sim (sources spill); not tried in game.

## Next
- Generation speed pass (cold generation still about 1.5x of before the overhaul).
- Falls taller than 2 where a river leaves the hills, if Nathan wants waterfalls.
