# The launcher (`orvale_launcher`)

## Purpose

The first window the player sees. It shows the latest update, a carousel of real screenshots, the saved worlds, the
settings sheets, and one round Play (or Update) button. It keeps the checkout up to date with `origin/main` (git and
cargo), builds the game when needed, starts the game with the right environment variables, and reopens itself when the
game closes. It is a windows-subsystem program on Windows, so it never shows a console window.

## Key files and entry points

- `crates/orvale_launcher/src/main.rs` (about 2,060 lines): `main()` (eframe window, borderless and resizable, min 960 x 640),
  `App` with `new`, `start_check`, `save`, `play(ctx, seed)`, `begin_update`, `drain_events`, `finish_confirmation`,
  `check_handover`, `check_game_exit`. Layout: `title_strip`, `column`, `worlds_card`, `icon_row`, `play_slot`,
  `status_block`, `carousel_controls`, `latest`, `sheets`. Settings body: `settings_body` (memory slider in MiB, worker
  threads, and the rest). RAM reading: `read_ram`.
- `crates/orvale_launcher/src/process.rs`: running git, cargo and the helper scripts without a console window.
  `quiet(cmd)` hides the child's window on Windows. `check(root, tx)` fetches `origin/main` and counts commits behind.
  `update(root, tx)` pulls and builds, streaming progress (`run_streamed`, `stage`). `relaunch`, `spawn_reopen`,
  `reopen_after`, `wait_until_exited`, `is_running`.
- `crates/orvale_launcher/src/single.rs`: one launcher at a time. An exclusive lock on `launcher.lock` in the config folder,
  owned by the OS (ends with the process, no stale lock). A second launcher is refused (confirm the exact behaviour in `single.rs`).
- `crates/orvale_launcher/src/graphics.rs`: the Graphics sheet (the second icon in the icon row) and the benchmark runner.
  `State` (picked card, last report, the run in progress), `body` (three preset cards, the Apply card that lists exactly
  what would change, the Test card), `worker` and `run_one` (a thread that runs the game and reads its frame log),
  `icon` (the monitor glyph). The logic is in `crates/orvale_shell/src/graphics_preset.rs`: `Preset` (Low, Medium, High),
  `apply`, `changes`, `detect`, `bench_settings`, `summarize` (frame log to `Sample`), `next_step` (which run is next),
  `BenchReport` (saved as `graphics_bench.txt` in the config folder).
- `crates/orvale_launcher/src/worlds.rs`: `load()` lists `saves/seed_<n>/` with each world's `time.txt`; `ago(played)` for
  "played 3 days ago". Read-only: the game writes these.
- `crates/orvale_launcher/src/ui.rs`: the drawn parts: the brand trim and divider, the round action button, the progress ring, the
  confirmation tick, small icons. Colours from `orvale_core::theme`.
- Patch notes in player language: `orvale_core::patch_notes` (`lines`, `plain`, `from_body`). The launcher also runs `git log` with `BODY_FORMAT` and caches `## Player notes` bullets from PR bodies in `notes.tsv` (config folder); `data/notes.tsv` is the offline snapshot (`scripts/write_updates.sh`). The Latest card and Update log draw `patch_notes::lines`, not raw titles.
- Shared logic in `crates/orvale_core/src/`: `update.rs` (`status_from_count`, `repo_root`, `is_compiling_line`,
  `build_fraction`, `locks_play`, the checkout and build-stamp decisions), `history.rs` (`parse_log`, `split_pr`, the
  feed cache at `cache_path`, `load_cache`, `save_cache`), `version.rs` (`label()`: version plus the short git hash, `+`
  when the tree has changes), `memory.rs` (the Memory setting's maths from the RAM the launcher reads), `settings.rs`
  (the settings file, see `game/player-save-and-settings.md`), `start_error.rs` (`last_error.txt`, shown by the launcher).

## Data flow

Start -> `single` lock -> `settings::load` -> `start_check` (`process::check`, in a thread) -> `Status` (up to date,
behind, locked). Play: `play(ctx, seed)` -> if behind, the update must run first (`update` locks Play when the checkout is
behind origin). The game starts with environment variables from the settings: `TERRANE_MEMORY_MB` from the Memory setting,
`TERRANE_MESH_THREADS` from the worker threads setting (0 means automatic). When the game exits, `check_game_exit` and
`check_handover` decide whether to reopen the launcher (`reopen_after`, `spawn_reopen`).

## Graphics presets and "Test this PC"

- A preset sets five settings (render distance, detail levels, leaf quality, cloud quality, smooth lighting) and nothing
  else. Applying one is a button press after the Apply card lists each change. A test never applies anything.
- The test runs the game hidden in capture mode: `TERRANE_CAPTURE=preset:spawn,leaves,far_view`,
  `TERRANE_CAPTURE_NOIMAGE=1`, `TERRANE_CAPTURE_HOLD=6`, `TERRANE_CAPTURE_SIZE=1920x1080`, `TERRANE_FRAME_LOG` and
  `TERRANE_FRAME_LOG_SETTLED=1`. Capture mode draws with vsync off, so the numbers show what the card can do.
- It starts at Medium. Medium comfortable tries High; Medium smooth but not comfortable stays on Medium; Medium not
  smooth tries Low. At most two runs. The slowest quiet window (about the heaviest view) decides: "smooth" is 60 fps there
  with the 95th-percentile frame under 25 ms, "comfortable" is 75 fps (`graphics_preset::TARGET_FPS`, `COMFORT_FPS`,
  `MAX_P95_MS`). Only frame-log windows marked `quiet=1` count.
- Each run gets its own folder, `<config>/bench/`, with its own `settings.txt`, through `ORVALE_CONFIG_DIR`
  (`settings::config_dir` honours it). The player's real settings file is not read or written by a test.
- The test refuses to start while the game is open, an update runs, the checkout is behind, or the panorama bake
  (`panorama::BAKING`) runs: any of those would share the card and skew the numbers. Play is refused while a test runs.
- The preset values are a first guess and not yet tuned on a GPU (see the session log of 2026-12-10).

## Invariants and gotchas

- The update is required to play when the checkout is behind `origin/main` (project decision). The launcher does not let a
  player play an out-of-date build.
- The launcher runs `git` and `cargo` in the checkout that holds its own executable (`repo_root`). On the PC, that is
  `C:\dev\Orvale`, which stays on `main`. Never run the launcher's update inside a worktree; `scripts/update_and_run.bat` switches
  branches (`docs/workflow/screenshots-and-machines.md`).
- A failed game build locks Play. `process::update` writes `target/build_failed.txt` (the commit) and the scripts do the
  same on failure. `process::check` reports `Status::NeedsBuild` while that file names HEAD and `target/built_head.txt`
  does not. Before this, a failed build after the pull left the old game exe playable, reported as up to date.
- The `.bat` moves the running exes to `*.old` before a build. It now moves them back first, and deletes the `.old` copies
  only after a successful build, so an interrupted build keeps a fallback.
- A game crash shows the crash card (`crash.rs`, words in `orvale_core::crash_report`); other errors show as a line in the status block. `crash_log.txt` (backtrace) is kept next to `last_error.txt`.
- To test the crash card on a real machine: run the game with `TERRANE_TEST_PANIC=1` (panic) or `=device_lost` (destroys the GPU device); it fires once when the window first settles in a world (`crates/terrane_app/src/test_fault.rs`).
- Errors show in the launcher window, not in a console. `build_log.txt` has the build output (`docs/pitfalls/build-and-run.md`).
- Only one launcher runs at a time, by the OS lock. Do not replace the lock with a file-existence check.
- The feed shows even when origin cannot be reached (`history` cache).
- The carousel shows real screenshots (`carousel_controls` and `paint` in `main.rs`). Keep the set in step with the look.
- Orvale names and text are game content in a tooling crate. That is allowed (the boundary rule covers engine crates only).

## Performance mechanisms and toggles

- The feed and status come from a background thread (`process::check`) and the cache, so the window does not wait on the
  network.
- Build progress is a fraction of compiled crates (`build_fraction`), read from the streamed output.
- Settings: `memory_mb` (Memory slider, MiB), `worker_threads`, `close_on_play`, `auto_update`, `check_updates`,
  `update_channel`.

## How to test

- `cargo test --release -p orvale_launcher` and `cargo test --release -p orvale_core` (the CI platform jobs run both on Windows and
  macOS, with `--locked`). Pure logic has tests in `update.rs`, `history.rs`, `memory.rs`, `version.rs`; the launcher's
  `main.rs` has its own (`finds_the_checkout_above_the_exe` etc.).
- `cargo build --release -p orvale_game -p orvale_launcher --locked` must succeed on both platforms.
- Visual: the PC run of `scripts/update_and_run.bat` after a merge, and Nathan's screenshot. The launcher has no capture preset.

## Related decisions

- `memory/decisions/2026/2026-11-30-launcher-settings-version.md`: the launcher, settings file, version and theme.
- `memory/decisions/2026/2026-11-30-launcher-redesign.md` (status not set in the file): one round button, sheets, cached feed.
- `memory/decisions/2026/2026-12-03-memory-setting-bounds-chunks.md`
- `memory/decisions/2026/2026-12-04-single-launcher.md`
- `memory/decisions/2026/2026-12-04-reopen-after-game.md`
- `memory/decisions/2026-12-10-launcher-graphics-presets.md`: presets, the test and its ladder.
- `memory/decisions/2026/2026-12-04-pc-checkout-on-main.md`
- `docs/GITHUB_SETUP.md` and `docs/workflow/screenshots-and-machines.md` (machines).
