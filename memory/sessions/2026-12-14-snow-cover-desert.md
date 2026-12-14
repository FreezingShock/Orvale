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
