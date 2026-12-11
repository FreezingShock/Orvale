# Session: world map speed, zoom and right-click menu (7 Dec 2026)

Thread: "Speed up and refine the world map" (project Orvale, cloud session, Linux container).

## Made
- Zoom no longer shows bare cloud on a zoom step. Each view now asks the map thread for the tiles one level
  coarser over the same ground as well (`map/draw.rs`, `paint_tiles`), and the thread renders coarse tiles first
  (`map/mod.rs`, `run`; the old sort put the finest tiles first, against its own comment).
- Five map levels, not four (`terrane_core::map::LEVELS`). At the fullscreen map's lowest zoom about 350 tiles
  were on screen, more than the caches hold (`TEXTURES` 160, `THREAD_IMAGES` 192). Level 4 is 1024 blocks a tile.
- Far cloud: level 4 and coarser get one cloud image per tile. The old repeat was one tile at those levels,
  which showed as a grid (`map/mod.rs`, `cloud`).
- Right-click on the fullscreen map opens a menu: Teleport here, Set home here, Centre map here
  (`map/draw.rs`, `MapPick`; `app/chat_keys.rs`, `map_pick`). Teleport lands on the map's surface at that column.
  Set home reuses the `/sethome` path (`set_home`). The map store is now shared with the views behind a mutex
  (`MapView::surface_at`), held for one tile at a time.
- Optional map timing log: `TERRANE_MAP_LOG=1` prints tiles by level, render ms and save ms every 2 s to stderr.
- Scripted inputs: `docs/workflow/input-scripts/world_map_zoom.input` and `world_map_menu.input`.

## Verified (and how)
- Headless: `xvfb-run` with `TERRANE_INPUT` on Linux (lavapipe software GL), seed 7. Both scripts exit 0.
  The menu script shows the menu, and teleport and set home run (report: "Teleported to -43.5 63 -33.5",
  "Home set at -43.5 63 -33.5").
- Map thread timings (one run each, 4-core cloud box, noisy):
  - Before: 224 tiles rendered, 1494 ms total thread time (zoom_out_a/b, zoom_in).
  - After: 141 tiles, 785 ms total. Worst single tile 120 ms before, about 50 to 60 ms after.
  - Store load of the test save (196 tiles): 6 to 9 ms. Save: under 1 ms.
- `cargo test --release -p terrane_core`: 211 passed (boundary guard included).
- `cargo test --release -p terrane_app map`: 9 passed.
- `cargo clippy --release -p terrane_core --all-targets`: same warning count as before the change.
- `cargo fmt --all -- --check`: clean.

## Not verified
- The flash itself. I did not capture a frame in the first 100 ms after a zoom step, so the fix is by reasoning
  and by the thread log, not by eye. Needs a look on the PC or Mac.
- GPU behaviour of the map and menu. Headless only.
- The menu uses egui's default menu look (egui 0.31), not the glass or bevel style from the Orvale look rules.
- The Teleport height is the map's surface (water included) plus one block. Unknown cells (never explored) fall
  back to the player's current height.

## Next
- Give the menu the Orvale style (glass or bevel), once Nate picks one.
- Raster cost is the rest of the map time: `terrane_core::map::raster` rebuilds a window of about 25k cells per tile.
  Reuse the window across neighbour tiles if the PC bench says the map still stutters.
- Mac and PC: check the zoom flash by eye; run `world_map_zoom.input` with `TERRANE_MAP_LOG=1`.
