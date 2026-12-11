# Beach grass colour (11 Dec 2026)

## Made
- Beach plants were drawn in the sand colour (`grass_color(Beach)` = sand, #d6c98c), so generated tufts on the beach looked pale grey or beige. Placed tufts used the same tint path, so they matched the generated ones.
- New `placement::plant_tint(biome)`: Beach plants take the meadow green. Every other biome keeps `ground_tint`. `Column.grass` and the sand ground are unchanged (the blend and map read them).
- Beach rules now use the tinted `grass_tall` and `grass_short` mix (as snow does), not the untinted `grass_dry`.
- Test `beach_grass_is_meadow_green_generated_and_placed_alike` (three seeds, 200x200 columns).

## Verified (and how)
- `cargo test -p orvale_core -p terrane_core`: all pass (749 + the rest).
- Headless lavapipe capture, release build, presets `waterline` and `shore_band` (seed 7), before and after. Before: beige tufts. After: green. Pictures in /mnt/project-files/beach-grass/.

## Not verified
- Seasons: the summer and winter presets were captured, but the HUD still read Autumn, so the season change on beach plants is not confirmed.
- Real GPU and Nate's seed (the grey-white screenshot came from his world). Needs a PC check.
- Other biomes: Steppe, Highland and Autumn still mix in untinted `grass_dry` on purpose. Not changed.

## Next
- Confirm on Nate's PC after merge: beach at his spawn seed, placed vs generated, and across seasons.
