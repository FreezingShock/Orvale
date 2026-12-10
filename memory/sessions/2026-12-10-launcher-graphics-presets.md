# Session: launcher graphics presets and "Test this PC" (10 Dec 2026)

## Made
- `orvale_core::graphics_preset` (new): `Preset` Low, Medium, High (five settings each), `apply`, `changes`, `detect`,
  `bench_settings`, `summarize` (frame log to `Sample`), `next_step` (the two-run ladder), `BenchReport` (saved as
  `graphics_bench.txt`). 10 tests.
- `settings::config_dir` honours `ORVALE_CONFIG_DIR`, so a test run has its own settings folder. Listed in `docs/REFERENCE.md`.
- `orvale_launcher/src/graphics.rs` (new): the Graphics sheet (preset cards, an Apply card that lists each change, a Test
  card with progress, cancel and the last result) and the worker that runs the game in capture mode. 4 tests with a
  stand-in game script (unix only): strong PC, weak PC, a crash or empty log, cancel.
- `main.rs`: `mod graphics`, `Sheet::Graphics`, a fifth icon (`ICONS = 5`), the sheet in `sheets()`, a Play guard while a
  test runs, and `graphics.poll()` each frame. `panorama.rs`: a `BAKING` flag, so the test waits for a bake.
- Docs: `docs/kb/tooling/launcher.md`, `docs/REFERENCE.md`, `memory/decisions/2026-12-10-launcher-graphics-presets.md`.
- Pictures: `/mnt/project-files/launcher-presets/` (sheet, Apply list, running, result).

## Verified (and how)
- `cargo test --release -p orvale_core` (687 pass), `-p orvale_launcher` (6 pass), `-p terrane_core --test boundaries`, and
  `sh tools/check_drift.sh --strict` all pass on Linux.
- The real game ran headless under Xvfb with the exact environment the launcher sends (software GPU, 640x360): it wrote a
  frame log with `quiet=1` windows, and the Low settings came from the folder `ORVALE_CONFIG_DIR` named.
- The launcher ran under Xvfb with xdotool clicks: opened the sheet, picked a card (Apply listed the changes), pressed
  Test with the real game (Medium then Low; software GPU, so 1 to 2 fps and Low was recommended), and with a stand-in game
  that logs 131 fps (Medium then High, High recommended, the sheet scrolled to Apply). Apply High wrote exactly the five
  values; fov and game folder stayed. The real settings file was byte-identical after a test (md5).

## Not verified
- No GPU run. The preset values, the 60 fps and 25 ms thresholds, the 6 s hold and the three poses are a first guess.
  Nothing says yet what a 3060 Ti or a MacBook Air scores, how long a run takes with a cold chunk cache, or whether the
  recommendation matches what Nate would pick by eye. GPU check pending (needs the PC thread).
- Windows and Mac: not built here. CI builds both. The unix runner tests run on the Mac job, not on Windows.
- Whether a hidden capture window on Windows produces steady frames for 20 s (the GPU check uses the same path, so it
  should).
- Cancel kills the game's own process only; a stand-in script's child `sleep` outlives it. The real game has no children.

## Next
- PC run: Medium and High on the 3060 Ti, a Mac run, then tune `Preset::values`, `TARGET_FPS`, `MAX_P95_MS`, the hold
  and the poses from the numbers. Report: time per run, fps, p95, recommended preset.
- Optional: the same preset chips in the game's Options > Graphics (`orvale_game/src/menu/options.rs`), using
  `graphics_preset::PRESETS`. Not started, to keep the launcher and game lanes apart.
- Mac's default clouds are Low; Medium sets High. Decide whether Medium should be platform-specific.
