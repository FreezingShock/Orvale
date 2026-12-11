# 2026-12-07 world map views (fullscreen map, map thread, N key)

## Made
- `crates/terrane_app/src/map/`: map thread (summaries, tile raster, 4 zoom levels, LRU images, explored autosave every 30 s to `saves/seed_<n>/map/`), `MapView` (≤6 texture uploads a frame, coarser parent stands in while a tile loads).
- `map/draw.rs`: camera, convex frame shapes with clipping (Plate, Circle, Rounded, Hexagon, Octagon, Diamond; used by the minimap PR), markers (player, person, creature, place), fullscreen map (drag pan, scroll and +/- zoom about the pointer, Space recentres, top bar with biome, coordinates and explored count, footer hints). Tint follows time of day (`map::daylight`).
- World thread feeds loaded chunk columns (lod ≤1) to the map thread after each batch.
- `Action::Map` (default N, rebindable), HUD map button first in the bottom-right row with a folded-map icon.

## Verified (and how)
- `cargo check`, clippy (no new warnings) and tests: terrane_core, terrane_app, orvale_core, orvale_game on Linux (ALSA dev installed).
- Boundary guard passes.

## Not verified
- Not run in a window; no GPU check yet. Pan feel, upload rate and texture memory need a PC run.

## Next
- Minimap (top right, frame shapes, compass, coords and biome plate, settings rows).
