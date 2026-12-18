# 2026-12-18 Title stages

## Made
- `orvale_core::title_stage`: a looping, smooth (Catmull-Rom, eased) camera path per dimension, heights above the ground under each key. Garden has one (a lap round the island looking in); the main world keeps the plaza orbit.
- `frame.rs` `title_stage_pose`: on the title, inside a dimension, the eye and view follow that stage. Before, Back to Title from the Garden used the plaza-cairn eye on the Garden's plan (wrong place).
- Streaming follows the eye (`sync_stream_centre`), so the stage's area is what loads.

## Verified (how)
- `cargo test -p orvale_core --lib title_stage`: loop closes, eye stays 6+ over ground, no jumps over 3 blocks per step.
- `cargo check -p terrane_app` builds.

## Not verified
- Never seen running: the Garden path's framing, mountains/rim visibility, and load cost on the title. No bench yet.

## Next
- Capture a `TERRANE_TITLE_T` preset inside the Garden and tune keys.
- Bigger idea: make the title own a fixed stage world at launch (no seed world needed), picking a stage per launch; reuse `stage_dimension`.
