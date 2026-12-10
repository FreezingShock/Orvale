# Session: graphics test thresholds from the first PC numbers (10 Dec 2026)

## Made
- `graphics_preset::Sample.fps_min` (slowest quiet window) and `COMFORT_FPS = 75`. Recommendations judge the slowest
  view: smooth 60 fps, comfortable 75 fps, p95 under 25 ms. `has_headroom` is now `comfortable`.
- The report file's `run` line gets a sixth number (`fps_min`); older reports still load, with the average as the floor.
- The launcher's result lines and reason text name the slowest-view rate.
- Decision `memory/decisions/2026-12-10-graphics-test-thresholds.md`.

## Verified (and how)
- `cargo test --release -p orvale_core graphics_preset` and `-p orvale_launcher` on Linux, including a test built from
  the coordinator's 3060 Ti ranges (Medium 85 to 106, High 74 to 98): the ladder tests High and recommends Medium.

## Not verified
- No new GPU run. The 3060 Ti result (Medium, High one frame under the bar) is from one run's ranges, passed on by the
  coordinator, not from the launcher's own report file. Repeat-run noise of the window minimum is unknown.
- Preset values are unchanged. High is only about 10% heavier than Medium on that card.

## Next
- Per-view numbers (coming from the PC thread), then a Mac run, then decide whether High should be heavier (render
  distance 10?) and whether to use the second-slowest window if one hitch skews the minimum.
