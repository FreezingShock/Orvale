# Session: Mac launch smoke test in CI (9 Dec 2026)

## Outcome (later the same day)
- The job was DROPPED from this PR: `.github/workflows/ci.yml` is back to origin/main. Three runs on hosted macOS
  all failed at the same point (see below), so per the coordinator's rule it was not kept red. The script stays.
- Run 3 (head 7adc5f7, 640x360, TERRANE_MEMORY_MB=1024, TERRANE_RING=off): same wgpu Out of Memory. So neither the
  window size nor the world budget nor the far ring is the cause. The cause is somewhere in startup allocation.
- To revive: a macOS run with a trace of the failing allocation (wgpu_core.rs:1965 is the failing call), then the job
  can go back in the form described under Made.

## Made (as first pushed, job later removed)
- `.github/workflows/ci.yml`: the `changes` job gets a `render` output (true when a rendering, UI or app crate, the
  smoke script or ci.yml changes). New job `launch-smoke-macos` on `macos-latest` builds `orvale_game` in release,
  runs the game with `TERRANE_INPUT=docs/workflow/input-scripts/launch_smoke.input` and uploads the pictures and report.
  Not a required check. Only flags. `app-macos` and the new job share one rust cache key (`app-macos`).
- `docs/workflow/input-scripts/launch_smoke.input`: start on seed 7, open the Escape menu (expect open), take a
  picture, turn the view, take a picture, quit. A panic or a failed expect fails the job.

## Verified (and how)
- Linux, same command as CI but under Xvfb (`xvfb-run`): exit 0, report PASS, two PNGs written, no panic.
  Local deps needed: libasound2-dev, libudev-dev, libxkbcommon-dev, libxkbcommon-x11-0, libwayland-dev, libxcb-cursor0.
- ci.yml parses as YAML.

## Not verified
- The macOS job itself has not run on GitHub. Whether a hosted macOS runner can create a Metal surface with the
  window hidden is unknown until the first run. If it cannot, the job fails at launch and should be read as "no GPU
  on hosted macOS", not as a game bug.
- The script covers the title-to-world path and the Escape menu. It does not cover the Pack, chat, or the
  launcher. Pack and chat checks exist in other input scripts.
- Pressing Escape a second time did not close the menu in the script (see Next).

## Next
- Watch the first `launch-smoke-macos` run on the PR. If the Metal surface fails on the hosted runner, pick the
  capture route instead (`TERRANE_CAPTURE=preset:spawn` with `TERRANE_CAPTURE_SIZE`) and say so in the PR.
- Find out why the second Escape does not close the menu in scripted input, then add a close check.

## First GitHub run (9 Dec, PR #823, head dd50bef)
- launch-smoke-macos FAILED: the game started and created its surface at 1280x720, then wgpu panicked
  "Out of Memory" (wgpu_core.rs:1965). So a hosted Mac can create the window and surface, but runs out of GPU memory.
- Fix tried: TERRANE_CAPTURE_SIZE=640x360 for the smoke step (hidden-window mode reads it). Passes on Linux at that size.
  Not yet confirmed on a macOS run.
- app-macos shows "skipped" on PRs by design (coordinator, 9 Dec): it runs on main only since PR 798.
- Run 2 (head 67c7824, 640x360): same wgpu Out of Memory. So window size is not the cause.
- Try 3: TERRANE_MEMORY_MB=1024 (minimum) and TERRANE_RING=off. Passes on Linux. If it still fails on a Mac, drop the job from PR 823 (coordinator's rule: no always-red job).
