# Tests, scripts and CI audit (12 Dec 2026)

Thread "Audit tests, scripts and CI speed" (audit 7 of the 12 Dec list). Measured in a 4-core Linux container
(release builds, software GPU) and from GitHub run logs. Nothing here was timed on Nate's PC, the Windows runner
or a Mac, so those numbers are GitHub's logs only.

## Answer
1. **CI cancelled most runs on main.** 75 of the last 100 CI runs on main were cancelled by the next merge
   (`cancel-in-progress: true`). `app-macos` runs only on main, so macOS was almost never checked to the end.
   Fixed in #1147: only pull requests cancel older runs.
2. **Tests are not slow; compiling is.** Local run of every test binary: terrane_core 109 s wall, of which about 70 s is
   the slowest few test files (ocean 19 s, stream_flight 19 s, shared 8 s, water_levels 8 s, trail_profile 7 s);
   orvale_core 79 s (village 27 s, village_fit 11 s); orvale_game 12 s; terrane_app 4 s (359 tests). Doc-tests: 0 tests,
   1 to 7 s of rustdoc per crate. No flaky test seen in one run each (not enough to prove none).
3. **Capture presets all load.** There was no check. #1148 adds `every_preset_name_loads` in `capture.rs`, which reads
   every name from `presets()` (over 100) and builds it. An unknown name stops the game at start, so a rename
   would have broken `gpu_check.ps1` silently. It runs in `app-windows` and `app-macos`.
4. **bed_sleep.input is not broken by ocean.** The bed lab is a floating stone floor at y 180, so the sea below does not
   matter. The real failure headless: the script clicks PLAY at 3 s, the title was not ready, the run stayed on the title
   screen and all three `expect aimed` failed. With a 12 s first wait it passes (3 PASS, exit 0). The first wait is now 12 s.
   Whether the PC failure has the same cause is not verified; check the next GPU-check report.

## CI timings (GitHub logs, PR runs 12 Dec)
| Job | Total | Slowest steps |
| --- | --- | --- |
| core-tests (ubuntu) | 3.0 to 4.9 min | terrane_core tests 91 to 155 s, orvale_core tests 68 to 111 s (both mostly compile and link), worldmap 12 s |
| app-windows (GitHub or nate-pc) | 10 to 14 min | build 380 to 530 s, test step 154 to 260 s |
| app-macos (main only) | 7.5 to 8 min | build 223 to 255 s, test step 182 to 194 s |
| changes, pick-runner | under 10 s | |
| lint (main only, informational) | 10 to 21 s | fails on every run (rustfmt debt); it costs nothing but shows red |

- The rust-cache step restores dependency builds only. The build step is the workspace crates themselves (terrane_app,
  orvale_game), compiled from scratch each time. That is why Cargo.lock-keyed caching does not shrink it.
- The Windows test step is 150 to 260 s although the same tests run in 16 s of test time here. Link time of about 100
  test binaries and Windows Defender scans are the likely cause; not measured. Cheapest next try: exclude the runner's
  `target` folder from Defender on nate-pc (needs Nate).
- Done: core-tests is one `cargo test -p terrane_core -p orvale_core` step (#1147).

## Input scripts (124 in docs/workflow/input-scripts)
Run headless on lavapipe, two at a time, 360 s timeout each, settings `cheats = true`. 27 of 124 had finished when this
page was written; the rest were still running. Failures so far: bed_sleep rc=1 188s 0P 3F;containers_furnace rc=1 73s 4P 1F;
- `bed_sleep`: fixed above.
- `containers_furnace`: fails `expect count orvale:iron_ingot 1 (got 0)`. The smelt is timed by game time and a software-GPU
  frame is capped at 0.1 s of it, so a wall-clock wait is too short headless. Not shown to fail on a real GPU.
  Fix when the PC report shows it: wait on frames, not milliseconds.
- Many scripts start with `wait_ms 3000` then click PLAY at 640,466. 18 scripts have a start wait this short. It is
  fragile on any slow machine for the reason in item 4. A `wait_title` command that waits until the title buttons are live
  would remove the guess; that is an engine change and was not made here.

## Left alone, on purpose
- Required checks (core-tests, app-windows) unchanged. No test skipped.
- No merge queue (personal repo). `incremental = true` in the release profile does not reach CI: rust-cache sets
  `CARGO_INCREMENTAL=0`.

## Next
1. After a few merges, count cancelled and completed main runs again (expect about 0 cancelled).
2. Read the next PC GPU-check report for bed_sleep and containers_furnace.
3. Try the Defender exclusion on nate-pc and compare the Windows test step.
4. Add `wait_title` to the script language and use it in the 18 short-wait scripts.
