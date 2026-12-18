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
