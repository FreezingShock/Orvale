# 2026-12-18 Garden music

## Made
- Music knows the dimension: `Moment::realm` (0 main world, `music::GARDEN` = 1), `Fits::realms`. Main-world tracks never play in a dimension and dimension tracks never in the main world. Biomes are ignored inside a dimension.
- Stepping through a portal fades the current track (FADE_OUT) and starts the new dimension's music after REALM_GAP (4-9 s).
- terrane_app character.rs passes `travel_dimension().unwrap_or(0)`; the stream thread wakes on a realm change.
- Three Garden tracks: Ondra's Rows (day), Honey Hour (any hour, 6/8 golden light), Furrow Lanterns (night).

## Verified
- `cargo test -p orvale_core --lib music`: 16 pass, incl. Garden coverage at every hour, no leaks into the main world, GARDEN matches thinway's id, and a portal swap test. Rendered all three (peaks 0.34-0.38).

## Not verified
- terrane_app not compiled here (no ALSA in the container); CI builds it. Not heard in game.

## Next
- Nate's listen (mp3s in project files music-garden/). Other dimensions add their id to `Fits::realms` the same way.
