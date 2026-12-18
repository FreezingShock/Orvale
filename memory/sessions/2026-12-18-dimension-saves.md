# Per-dimension saves and the Garden void rescue (audit item 4)

## Made
- `App::world_folder()`: chests, signs and banners read and write `<world>/dim_garden` inside the Garden and the
  seed's folder at home. A trip saves the old world's files first, then loads the new world's (`world_files_save`,
  `world_files_load` in the swap).
- Waypoints: the Garden shows only Spawn (its way home); the world's list is read again on return. Waypoints are
  never written from the app, so nothing leaks.
- Pose rule (explicit): a save made in a dimension keeps no pose; a relaunch wakes at the world spawn.
- Void rescue: below `garden_layout::VOID_RESCUE_Y` the player goes back to the arrival spot, falls reset
  (`thinway::dimension_void_y`). Time of day stays one shared clock (Nate).
- dimension_stress.input: edge 4 steps off the island and checks the rescue (dimension 1, health 99-100).

## Verified
- `cargo check -p terrane_app`, boundary guard.

## Not verified
- Not run. The PC stress rerun covers the void edge; chests/signs in the Garden need a hand check.
