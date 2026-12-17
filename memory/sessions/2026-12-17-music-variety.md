# 2026-12-17 Music variety and audit

## Made
- Audit of orvale_core::music: 12 tracks, felt piano / pad / bass / bell made from damped resonators and wavetables, one shared reverb and tape. About 1% of one core while playing, so no perf work was needed.
- Gaps found: the three newest biomes (MapleSpruce, Cherry, OldGrowth) had no track of their own; night had one dedicated track (Lantern Hours).
- Three new original tracks: Petalfall (cherry/meadow by day, any biome in spring), Moss Hollow (old growth, maple-spruce, pines), Starfold (night anywhere, 52 bpm, the calmest).
- Under Bough now also plays in MapleSpruce and OldGrowth; Long Grass in Cherry.
- `Fits` builders (`Fits::WORLD.day().biomes(..).seasons(..)`) and an "adding a track" note in tracks.rs.
- Tests: biome coverage now includes all 14 biomes, plus a new test that every biome has a track of its own.

## Verified
- `cargo test -p orvale_core --lib music`: 14 pass. Rendered the three new tracks with examples/music_render (peaks 0.32-0.38, 140-208 s).

## Not verified
- Nobody has listened to the new tracks yet (mp3s in the project files, music-v2/).

## Next
- Nate's listen; retune by ear if a track is too busy. More night variety for snow and desert if wanted.
