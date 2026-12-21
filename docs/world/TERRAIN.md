# Terrain rulebook

Shape of land, water and biomes. Read before touching landforms, rivers, biomes, mountains or island edges. Newest from Nate wins.

Check your work with `tools/snap.sh` (3D views of any spot, the Garden included, in seconds a view; see `docs/kb/PATTERNS.md`).

1. Sea level is 47 (water top 48). Foam only at the coast. (manual)
2. Water: mostly narrow fordable rivers, few wide ones; rivers reach the sea and never climb; levels step down with generated falls. (test: `tests/water_banks.rs`, `tests/river_fluid.rs`, `rivers_never_climb`)
3. Banks hold the water; lakes sit in basins at their own flat level. (test: `water_is_contained`, `every_lake_has_water_and_a_level_at_or_under_the_ground`)
4. Biomes follow climate bands: cold high up and far from the equator, hot biomes beside sensible neighbours, no desert ring inside mountains. Meadow 25-28% of land. (tool: `biomemap <seed> <dir> 32 768`; manual)
5. One biome chain: `terrain::land_biome`. New biome touches gencache BIOMES, the exhaustive test, bins' biome arrays. (test: exhaustive biome tests)
6. Mountains rise through foothills, shaped all round into the rim, with snow; snow-line follows altitude. (test: `mountains_rise_through_foothills`)
7. Islands have a deep, complete underside, deeper inland than at the coast; the void below is air. (test: `inland_is_deeper_than_coast`, `bottom_is_above_floor_and_deterministic`, `column_below_soil_is_solid`)
8. Varied heights and exposed rock; no wide flat plains. (test: `terrain_has_varied_heights_and_rock`)
9. Terrain is endless and deterministic from the seed; landmarks exist once; the seed picks the spawn biome. (test: `deterministic`; manual)
10. Smooth transitions: farmland to hills to mountains, no hard cuts at biome borders or LOD seams. (manual; check coarse-water seam)
11. Cost: any terrain change benches generation before and after (seed 7); perf work sits behind toggles. (manual)
12. Mountains are realistic and shaped all the way round, rounding into the island rim, with snow and a smooth climb from foothills. (manual)
13. Island edges are visibly not farmland: wild grass, plants and big old oaks. (test: `the_coast_is_wild_and_has_old_oaks`)

## Ideas to try
- Rain-shadow moisture once climate can read height; valley-aligned rivers fed from mountain snow; cliff layering with strata colours; scree and talus below cliffs; a slope histogram test per biome.

## How to add a rule
Append new rules from Nate with his date, marked test or manual. Work that teaches a lesson adds a rule in the same PR.
