# Snow cover stuck on in a winter desert (14 Dec 2026)

## Made
- `app/weather.rs`: where `Local.never_snow` is set (desert, steppe), settled snow now melts in 20 s whatever the season. Before, melt needed `cold < 0.45`, so in winter the cover held at 1.0 and the shader painted every open top face flat snow-white (no pattern), lit pink at sunset.
- Test `snow_clears_where_it_never_snows_even_in_winter`.

## Verified
- The new unit test passes. Read-through: `weather_albedo` mixes top faces fully to one colour at cover 1, which matches Nate's screenshots (flat tops, patterned sides).

## Not verified
- Not reproduced or seen on a GPU. Cause is from code and Nate's screenshots (biome Desert, Winter in the sidebar), not a bisect. TERRANE_BLEND=off A/B not run; the blend PRs (#1326, #1327) are not implicated by the shader path.

## Next
- Snow cover is one global number for the player's biome, so snow still paints distant desert tops while the player stands in a snowy biome. A per-block biome gate would fix it.
- PC check: winter, spawn in desert, tops show sand pattern.

## Follow-up: per-chunk dry flag
- `Ranges.dry` set in `mesher::dry_ground` from the biome of the chunk's centre column (game supplies `never_snow` via `mesher::NEVER_SNOW`, set in `app::new`). `pool::DRY_BIT` (instance bit 30) carries it; `shade` reads it as bit 9 of the mask word and drops settled snow. `TERRANE_SNOW_BIOME=off` turns it off.
- Verified: build, shader validation tests, boundary guard. Not benched on GPU (one cached column lookup per chunk mesh; no per-frame cost). Not seen running. Chunk granularity, so a biome edge inside a chunk follows its centre.
- Note: Nate asked for real 1/8 snow layer blocks (separate thread) that will replace this shader snow.
