# Session: farming part 3b (planting, growth, fertilizer, harvest)

## Made
- Wheat seeds and fertilizer items (generated lump art, `item_look.rs`), fertilizer recipe (2 sap + 1 dirt, makes 2).
- Right-click tilled dirt with seeds sows a sprout above it (`worker.rs` `UseKind::Plant`). Survival uses one seed.
- Growth: a check every 20 ticks over loaded chunks (`worker::grow_crops`), using `crops::grow` with window semantics.
  Only wet tilled dirt grows. Growth counts only while a chunk is loaded.
- Fertilizer: right-click tilled dirt (or the crop) moves a crop 1 to 3 stages, green particles (`character_fx::sprout`).
- Harvest: breaking ripe wheat gives 1 to 3 seeds on top of its wheat (`loot::seeds_for_block`, HUD and Collections).
- Ripe wheat is drawn at `crops::wheat_height` scale (0.7 to 1.0).
- Input script `docs/workflow/input-scripts/farming_crops.input`; captures in `/mnt/project-files/farming/crops/`.

## Verified (how)
- `cargo test --release -p orvale_core -p terrane_core`: pass, except two tests that fail on main without this change:
  `updates::the_bundled_snapshot_groups_into_milestones` (fails on the baseline too) and
  `start_error::a_panic_on_another_thread_is_recorded` (failed in this run; not checked against main).
- `cargo test --release -p terrane_app`: pass, including new worker tests for sowing, wet/dry growth and fertilizer.
- Headless script run under xvfb (Linux): till, sow, fertilize x7, harvest all ran. Report shows seeds 4 to 3 to 6 and fertilizer 8 to 4.

## Not verified
- Growth over real time. The script does not wait a stage period (60 s per stage on wet dirt).
- The 1/16 sink: ripe wheat stands on the 15/16 surface with a visible gap. Needs a y offset on the prop (`terrane_props`).
- Look: the crops look too large next to the tilled patch, and the early stages look alike. Needs Nate's eye.
- GPU check on the PC or Mac: not run.

## Next
- Prop y offset so wheat sits in the tilled dirt.
- Wet-field growth capture with the farm lab fixture (#632) once it is on main.
- Decide whether crops grow while unloaded (needs a planting tick stored per crop).
