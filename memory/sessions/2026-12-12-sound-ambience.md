# Sound overhaul, part 2: ambience (12 Dec 2026)

## Made
- `sound/ambient.rs` (new): `Ambience` director, `Scene`, `Bed` (wind, gale, leaves, water, cave, underwater) and
  `Spot` (trill, whistle, song, cricket, owl, frog, woodpecker, gull, drip) with recipes; `scan` looks around the eye
  (open sky over 9 columns, water and leaves over 25 columns, about 750 block reads).
- `sound/synth.rs`: `Warble` (gliding, vibrato sine for birds and owls), `Pulses` (crickets, frogs, woodpecker),
  `Bed` (windowed band noise with a slow gust wave; the sine window makes overlapping copies add to a steady level).
- Cache: two variants for beds (`cache::variants`), four for the rest. Limits: 32 voices, 192 keys.
- App: `ambient_sounds` in `app/character.rs` (called every frame after health); world thread answers
  `Cmd::Listen` with `Msg::Surround`. Biome read from the terrain column at each look, not every frame.
- `sound_preview` writes `ambient_demo.wav` (65 s: meadow day, forest, shore, meadow night, cave, mountain).

## Verified (and how)
- Tests: 6 new in `ambient` (every biome has a bed day and night, birds by day in woods and crickets at night in
  grass and none in desert, cave hums and underwater is only a rumble, bed copies every 1.5 s spread left and right,
  scan reads field, cave, shore and canopy, ambience level under footsteps). Full orvale_core, terrane_core and
  terrane_app suites pass.
- Demo level per place: steady within 3 to 6 dB (gusts), means -31 to -40 dB. A first version with a Hann window
  pumped 3 dB every 1.5 s; the sine window fixed it.
- Cache 23.9 MB with ambience (main 33.6 MB).

## Not verified
- Nothing heard by anyone. Not run in the game. The scan's thresholds (6 water columns, 10 leaf columns) are guesses.
- The ambience follows the World slider; there is no separate Ambient slider (settings and options are other
  threads' files right now).

## Next
- Sound events added for the block menus (AnvilUse, EnchantApply, TableOpen) and sword abilities (ArcCleave,
  Frostfall, Wildstep, Fizzle) and beds (BedLieDown, BedWake); the owning threads wire the call sites.
- Listen on the PC: ambience level (`ambient::LEVEL`), bird rates, cave hum.
- An Ambient volume row in Options once that file is free; rain and snow beds once weather exists.
