# Map: column feed lag measurement (2026-12-07)

## Made
- `TERRANE_MAP_LOG` now also prints column feed lag: time from the world thread sending `Feed::Columns` to the map thread handling it (last and worst per 2 s).
- No behaviour change.

## Verified (and how)
- `cargo build --release -p terrane_app`: builds. `cargo test --release -p terrane_app map`: 9 passed.
- Headless walk (xvfb, `TERRANE_INPUT`, minimap opened, walk 240 frames): one tile drawn at level 4 in 847 ms (cold raster, first draw). No column-feed line printed, so the walk reached no new ground.

## Not verified
- The new-chunk latency is not reproduced. Headless walking is too slow (a few frames a second) to cross into unexplored ground in a short script.

## Next
- Measure on the PC (lag line) while walking into new ground.
- Check the 847 ms cold raster: first-draw cost of a level-4 tile on the map thread.
