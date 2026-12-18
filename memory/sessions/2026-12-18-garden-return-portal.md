# Garden return portal, HUD pass, stress scripts

## Made
- Way home (Nate, 18 Dec): a fixed gateway at the Garden's middle (`thinway::dimension_return`) opens with its
  conjure animation when the player comes within `RETURN_NEAR` (8) and closes past `RETURN_FAR` (11). While it
  stands, the main world is staged at its spawn; walking through lands at the world spawn. No arms for a fixed
  gateway (`GatewayState::fixed`). Arrivals stand `ARRIVE_BACK` (12) blocks south, facing it.
- The wheel fizzles inside a dimension (the portal is the only way home). Home-to-the-spot-you-left is gone.
- HUD: Spawn waypoint points at the return portal inside; biome row empty and no biome card; weather forced clear
  inside, the world's own on return. A save inside keeps no pose (a relaunch wakes at the world spawn).
- Scripts: `dimension_stress.input` (10 round trips, a gateway left standing, a double conjure, backing off the return
  portal), `thinway_garden.input` and `garden_spawn_views.input` updated for the portal.

## Verified
- `cargo check -p terrane_app`; orvale_core test `garden_spawn_stands_on_ground_inside_the_border` (arrival on ground,
  clear of the portal's reach).

## Not verified
- Not run: the stress script and a visible-window bench go to the PC via the coordinator.
- Still open: waypoints, chests, signs and banners are per world file, so main-world ones show/save in the Garden.
  The portal sits on `SPAWN`; switch to `garden_layout::RETURN_PORTAL` once #1594 merges.
- Spawn and return portal are one spot on the island edge (Nate 18 Dec): portal faces inward; arrivals stand 12 blocks in front facing the island. Script op `stand_return` puts a test in front of the portal.
