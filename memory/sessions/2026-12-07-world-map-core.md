# World map core (PR 1 of the world map series)

## Made
- `terrane_core::map`: `summarize` (chunk column to map cells), `MapStore` (tiles of 64 blocks, finer levels never
  overwritten by coarser, save and load), `raster` (3D diorama tile with top, south and west faces, shadows, foam
  and cloud fog),
  `cloud_tile`, `downsample`, `daylight`.
- `Shared::loaded` in `world.rs`: a chunk if the view holds it, without generating.
- `mapsheet` bin in `orvale_core`: draws the map from generated chunks and times each step.
- Decision: `memory/decisions/2026-12-07-world-map.md`.

## Verified (and how)
- `cargo test --release -p terrane_core`: all pass, 11 new map tests (summary, water depth, level priority, save round
  trip, cloud tile equals raster of unseen ground, south and west faces and shadow, plateau not shifted, downsample, night tint).
- Clippy on `terrane_core`: no new warning (the one on main, `plan.rs`, remains).
- `mapsheet` on the 4-core Linux cloud box (Intel Xeon), seeds 7 and 2026, 16 x 16 chunk columns around spawn:
  summary 0.09 to 0.11 ms per chunk column, raster 2.2 to 2.3 ms per tile on one thread (3D view), downsample 0.46 ms per
  tile, save 64 tiles in 2.8 ms (1.2 to 1.6 MB), load in 1.9 ms. Pictures: `/mnt/project-files/world-map/`.

## Not verified
- Nothing in the app yet: the map thread, the views and the settings are the next PRs.

## Next
- PR 2: map thread fed by the world thread, texture cache, fullscreen map, HUD map button, keybind.
- PR 3: minimap shapes, compass, coordinates and biome, minimap settings.
