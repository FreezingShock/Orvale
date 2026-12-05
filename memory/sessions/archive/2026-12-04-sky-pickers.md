# 2026-12-04: Time and season pickers set the sky clock and season

**Changed**
- `crates/orvale/src/seasons.rs`: `CHOICES` (Morning 8.5, Noon 12.5, Afternoon 15.5, Evening 19.0, Night 22.0, Midnight 0.0) and `choice(hour)`, which names the nearest choice to the clock. Test: each choice reads back as itself.
- `crates/terrane_app/src/menu/mod.rs`: `Act::SetTime(f64)`, `Act::SetSeason(u32)`, and `Menu::clock`, the live (time choice, season name) for the chips.
- `crates/terrane_app/src/menu/pause.rs`: the Time and Season chips show the live values. Picking a choice sets the clock or season at once and returns to the pause page. The "not applied yet" note is replaced with "Changes the sky at once."
- `crates/terrane_app/src/app/mod.rs`: the app sets `menu.clock` each frame, and applies `SetTime` with `set_hour` and `SetSeason` with `set_season_day`, keeping the day within the season.

**Verified**
- `cargo test -p terrane_app -p orvale` and the boundary test. Captures `pause_menu+glass`, `time+glass` and `season+glass`: the time picker shows Morning as the current choice, matching the capture's start time.

**Not verified**
- Hover on the chips in a run (only the cursor and outline are set, and they are not captured). Setting a choice in a live run, which would move the sun and season. The PC GPU look.
