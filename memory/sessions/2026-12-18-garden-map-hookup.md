# Garden map plugged into the Garden dimension

## Made
- `thinway::dimension_blocks(1)`: `garden_layout::cell` names resolved to block ids once (hooks fall back until
  their block exists), handed to `World::with_blocks`. Border back to `garden_layout::BORDER_HALF` (160).
- `thinway::dimension_spawn(1)`: arrivals stand at `garden_layout::SPAWN` (origin), inside the border.
- Authored worlds keep no gen cache and grow no terrain plants or seabed props (mesher).
- Script `input-scripts/garden_spawn_views.input`: noon, four spawn angles, an overlook and a high wide shot.

## Verified
- Test `garden_spawn_stands_on_ground_inside_the_border`; `cargo check -p terrane_app`; boundary guard green.

## Not verified
- Not seen on a GPU yet: the PC run of garden_spawn_views.input gives the first look. Chunk build cost of the
  layout function not measured.

## Next
- Void rescue (garden_layout::VOID_RESCUE_Y), Garden chests/signs saving to its own files.
