# Fog banks, lightning bolts, puddles

## Made
- Core: `Sample::fog`, `weather::fog_at`, `Climate::fog_chance` (game table in `seasons.rs`); two tests.
- App: eased fog and puddle level, bolt azimuth/seed, restrike flicker, distance-based thunder delay, `wx2` globals slot
  (after `wx`), toggles `TERRANE_FOG_BANKS`, `TERRANE_LIGHTNING`, `TERRANE_PUDDLES`, presets `weather_fog`,
  `weather_fog_low`, `weather_puddles`, `weather_bolt`.
- Shaders: `fog_bank` + `lightning_bolt` appended to atmosphere.wgsl (one call line each in `sky_fog`, `sky_full`);
  `puddle()` rewritten on its own level. Thunder takes a pan from the strike azimuth (`Ambience::thunder` gained `pan`).
- Agreed with the lighting thread: its `look` slot goes at the end of Globals, mine is `wx2` after `wx`; it dims god rays by `g.wx2.z`.

## Verified (and how)
- `cargo test --release` for terrane_core and orvale_core (all pass), terrane_app weather tests; headless lavapipe captures
  in /mnt/project-files/weather-fog-storm/ (fog, fog_low, bolt, puddles, storm): fog fills the plaza at 7:00 with warm
  light, bolt forks across the sky, puddles mirror the sky.
- Lavapipe A/B on/off: 1.8 fps either way, inside noise.

## Not verified
- Real GPU look and cost (PC check needed: weather_fog, weather_fog_low, weather_bolt, weather_puddles on/off).
- Thunder never heard; the sound thread may want a close-strike crack (events below).
- Fog bank height range (54 to 84) is tuned on seed 7 spawn only; check other biomes and the sea.

## Next
- Sound: `ThunderCrack` for near > 0.7 (delay under 1 s), keep `Thunder` roll for far; `PuddleSplash` footstep in a puddle.
- Fog: sun disc and god rays dim by `wx2.z` (lighting thread), fog sound bed (damp, hushed birds).
