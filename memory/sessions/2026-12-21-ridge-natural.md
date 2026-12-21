# The ridge tunnel and its waterfall look natural (21 Dec 2026)

Second pass after the PC check of PR 1854. Nate's words for the river: "naturality, some curvature, and elevation changes
(add stairs on the side) and make it natural drops".

## Made
- Tunnel: more bends, water two to four blocks wide, walls that stand back unevenly, a rough vaulted roof about three
  blocks tall, and a floor of the mountain's stone with a little worn paving. Two walkable blocks each side. Beside each
  drop the bank comes down in half steps. The valley bridge keeps its brick.
- Mouths: vaulted openings in bare rock. The lakes' sheer cuts over them are laid back into broken slopes, which also
  lowers the snowy knob by the reservoir. The hump there falls away gently over 18 blocks.
- Fall: ledges of six different heights with ragged lips. No tree crown stands between it and the path below (`trees.rs`).
- The reservoir dock stops at the river's walkway instead of running planks and fence into the tunnel.

## Verified (and how)
- Full `orvale_core` suite and `all_garden_water_is_settled` pass. Headless captures from the PC check's poses.
- `the_ridge_river_never_sees_the_sky_inside_the_mountain` still requires rock over every tunnel column. Within 18 blocks
  of the spring pool and 34 of the reservoir it no longer requires the original surface, because that is laid back.

## Not verified
- Real GPU look, and walking the tunnel in play.

## Next
- PC recheck of the same poses. Only two drops: a third needs the spring pool raised, since each must be two blocks.
