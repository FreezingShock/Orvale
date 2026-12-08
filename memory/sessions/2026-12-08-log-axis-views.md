# Session 2026-12-08: per-axis log views for the GPU check

## Made
- Axis strip in the log lab (z 11): trunk lying along x, upright, trunk lying along z.
- Preset `log_axis` (env `TERRANE_LOG_LAB=1`): `log_axis_x` and `log_axis_z`, one close view per axis.
- Test: the strip holds the right ids. Reference line in docs/REFERENCE.md.

## Verified
- `cargo test --release -p orvale_core logs`: pass (strip test included).
- Game builds on Linux. Captures under xvfb (software Vulkan): `log_axis_x` shows the rings on the end facing the
  camera with the upright log behind; `log_axis_z` shows rings on the end facing the camera and bark on top and sides.
  The first pass put the camera inside the lab rows; moved clear of them.

## Not verified
- The PC GPU check: needs to run `log_axis` on the PC to confirm the grain on real hardware.

## Next
- Chests and furnaces facing (decision 2026-12-08-axis-logs, Not done).
