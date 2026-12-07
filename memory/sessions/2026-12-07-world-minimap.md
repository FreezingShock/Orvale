# 2026-12-07 world minimap and map settings

## Made
- `map::draw::minimap`: top right, the same tiles as the fullscreen map clipped to the chosen frame (Plate default,
  Circle, Rounded, Hexagon, Octagon, Diamond), dark bed, inner shade, map-edge line and thin ember rim, compass letters
  on the rim (N in ember, turn with the map), markers, and a plate under it with coordinates and biome.
- Settings (orvale_core): `minimap`, `minimap_shape` 0-5, `minimap_size` 120-280, `minimap_span` 48-512 blocks,
  `minimap_rotate`. Options > Interface has a Minimap group for all five.
- Hidden with the HUD, under the Pack, and while the fullscreen map is open.
- Fullscreen map: the corner readouts and the date pill no longer draw over it; the wheel now comes through the app's
  wheel handler (one source), so scripted runs can zoom it.
- `docs/workflow/input-scripts/world_map.input`: minimap, open with N, zoom, drag, Space, scroll, Escape.

## Verified (and how)
- Ran the game under xvfb (Linux, software Vulkan) with `world_map.input` on seed 7 for Plate, Circle with rotate at
  220, and Hexagon at 96 blocks. Shots in /mnt/project-files/world-map/. Zoom, pan and close work; the expect passes.
- Tests: terrane_core, terrane_app, orvale_core; clippy has no new warnings.

## Not verified
- Not seen on a real GPU (PC or Mac). Frame cost of the minimap on the 3060 Ti not measured.

## Next
- Entity markers once entities exist (the `Marker` kinds are ready).
- Waypoints on the map (Place marker) if Nate wants them.
