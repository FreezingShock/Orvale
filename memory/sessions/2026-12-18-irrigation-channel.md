# Irrigation channel overhaul (18 Dec 2026)

## Made
- New model (`garden_blocks::irrigation_channel`): a DRY stone base 14/16 high (level with tilled dirt), a trough along its axis, and a drain through each lip, one step below the trough floor, so it reads as feeding both sides. Wet states fill the trough and drains with water.
- Four blocks, one item (`irrigation_channel`): along x / z, dry / wet. Appended to `garden_blocks::NAMES` (so the older ids do not move). Variants are not items (`models::is_variant`, `variants::family_key`).
- `orvale_core::irrigation`: a run is channels end to end on one axis; water touching any cell wets the whole run, and it dries when the water goes. Pure, tested (`want`).
- Worker: placing turns the channel to the way the player looks; `schedule_channels` queues fill/drain jobs through the wetness queue, later the farther away, so the water ripples down the run. `rehydrate_cell` applies them.
- Hydration: all four channel blocks water tilled dirt like water (`farming::hydrated_by`, from #1600; this branch is stacked on #1600).
- Garden: field channels use the z block when the rows run along z (`fields.rs`, new hook `IRRIGATION_CHANNEL_Z`); they stand flush with the 14/16 tilled dirt. Garden channels are generated dry (they still wet soil).
- Garden lab: a dry run, a wet run beside water, a z run (`garden_lab_channels` view).

## Verified (and how)
- `cargo test --release -p orvale_core` passes, including 4 new `irrigation` tests; `cargo check -p terrane_app` builds.

## Not verified
- Not seen running in game (water ripple, placing by look). The headless `garden_lab_channels` capture framed only ground and a wall, so the new model has not been seen; the lab cameras may be stale after the Garden redesign. Needs a PC or Mac look.
- Mac build not run here; CI checks it.

## Next
- Optionally make Garden channels start wet when a lake or aqueduct touches them (the layout is dry today).

## Follow-up (same day)
- Garden field channels now start wet when water touches their run (`garden_layout::cell_in` -> `channel_run_is_wet`, same rule as `irrigation::want`, remembered per run). Hooks `IRRIGATION_CHANNEL_WET` / `_Z_WET`.
- Touch rule now also counts water beside the channel's foot (`irrigation::TOUCHES`).
- Result on the current map: 1217 field channels, 0 wet. No field channel run touches a lake, river or the aqueduct today, so nothing looks different yet; the path is only unit-tested on the runtime side.
- Lab capture fixed: the game binary comes from `-p orvale_game` (not `terrane_app`), and the channels view moved back and up. Shot at /mnt/project-files/irrigation-channel/garden_lab_channels.png.

## Waterfalls (Nate, 18 Dec 04:00 UTC)
- A run's end can drop onto a lower, lined-up run that starts in the next column, any drop up to 16, with only air or ribbon between. While the high run is wet, a ribbon of water (four non-item blocks `irrigation_fall_xp/xn/zp/zn`, a thin water sheet the width of the trough) stands in those cells and the low run fills. Falls chain down any number of steps (`irrigation::change`, `feeder`, `pending`).
- Worker: `schedule_channels` seeds from channels at, beside or below the edited cell and queues every channel and ribbon cell that changes, later the farther away; `rehydrate_cell` applies `irrigation::change`.
- Verified: 7 `irrigation` unit tests (fill, chain, blocked fall, dry top, pending); lab capture `garden_lab_falls.png` shows a ribbon dropping from a high run onto a lower one.
- Not verified: placing/breaking in game, ripple timing, Garden terraces (the generator does not place falls; only player-built or lab runs).

## Fall shape fix (Nate's note on garden_lab_falls.png)
- The ribbon's top cell is now a short variant (`*_top`, as tall as the high channel's water, voxel 9), so the fall starts at that water level. The landing channel cell is a new "fed" variant (`irrigation_channel_fed_*`) with the ribbon running down into its trough, so the fall goes into the block below. 8 more non-item blocks; `irrigation::change` picks them.
- Verified: orvale_core tests pass; capture garden_lab_falls_v2.png.

## Any height, water landings (Nate, 18 Dec 04:21 UTC)
- `FALL_MAX` is now 128 (any height a player builds; only bounds the scan). A fall may land in a water block as well as a lower channel: ribbon from the water's top up to the channel end, from a channel on any side. The worker also seeds from edits to water or air that may sit under a fall.
- Verified: new test `a_fall_can_be_any_height_and_can_land_in_water` (70-block drop into water); all irrigation tests pass. Not seen in game.

## Infinite source (Nate, 18 Dec 05:10 UTC)
- Every channel is its own infinite water source: `irrigation::wet_at` is always true, so a placed channel fills itself, never drains, hydrates soil, and feeds falls and the water blocks below them with no lake or stream. Water touching a run no longer matters. Tests rewritten (`every_channel_fills_itself_and_stays_full`, falls need no water).
- Left to the map thread: Garden-generated channels should use the wet hooks everywhere (`garden_layout::channel_run_is_wet` is still the old touch rule); I did not edit garden_layout.

## Generated falls and missing water faces (Nate, 18 Dec 07:03 UTC)
- Garden falls now exist from generation: `garden_layout::cell_in` resolves ribbon cells and the fed landing cell (`fall_into`, remembered per column) wherever a generated channel ends above a lower channel or water with clear air between. Test `generated_channel_falls_have_ribbons` checks 105 ribbon cells / 51 channel landings, and that `irrigation::change` agrees with every one (nothing wants to change at load).
- Faces vanished because `mesh::water_quads` drew a water face only against AIR (`== 0`), so a ribbon, channel or any prop/slab beside water hid that face (a mesh test shows 1 of 6 faces before). It now uses `class_of(..) == C_AIR`, the same rule the solid mesher uses for such neighbours. Test `water_keeps_its_faces_against_prop_blocks`.
- Lab: `garden_lab_water` (+`_top`) shows a fall landing in a pond with a channel at its side, plus a control pond. The pond's dark-blue rim is the lab's own look (the control pond has it too), not a missing face. Captures in /mnt/project-files/irrigation-channel/ (water_faces_before/after).
- Not seen on a real GPU.
