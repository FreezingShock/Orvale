# 2026-12-13 Info sidebar (Nate's pick A)

## Made
- Right-hand info sidebar under the minimap and its coordinate plate: sunset/sunrise countdown, weather, the open quest with a goal bar, skill XP gained this session (top three), the companion at your side.
- Icons are Nate's glyphs (hourglass, spark, droplet, snowflake, quest, skill glyphs, companion); every value is Micro 5 (`look::number_font`). Names Spectral, plate style panel.
- Engine side is generic: `Game::info_side_ui` plus `SkyFeed` (season, sun up, real minutes to the next horizon crossing, rain, snow, overcast). `Sky::sun_turn` scans the next day in 12-minute world steps.
- Game side: `crates/orvale_game/src/info_side.rs`. Setting `info_side` (default on), Options > Interface > Minimap > Info sidebar.
- Capture preset `hud_info_side` (made-up session gains and companion; `+wx=rain`, `+h=17.5` work).

## Verified (and how)
- `cargo build --release -p orvale_game --no-default-features`, fmt check, `info_side` unit tests, boundary guard test.
- Headless captures (lavapipe): clear, rain at dusk, snow at night, in /mnt/project-files/info-sidebar/.

## Not verified
- Real GPU look (PC or Mac). Windows and Mac builds (CI).
- F1 hide: the sidebar simply disappears with the HUD, it does not slide like the other pieces.
- Real session gains and a live companion (the preset uses made-up ones).
- Bed row from the mockup is not built (no readable respawn-bed state on the profile).

## Next
- Slide with the F1 hide move; optional Collections milestone row; nearby village or waystone row once a source exists.
