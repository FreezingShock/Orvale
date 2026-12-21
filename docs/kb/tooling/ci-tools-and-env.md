# CI, the guards, the tools, benches, scripts and every TERRANE_ variable

## Purpose

The checks that run on every change, the guard tests that keep the engine clean, the scripts a player or Nathan runs,
and the developer binaries and environment variables a thread needs to measure or capture. Read this file when you need
to know what runs, what it proves, or which switch to flip.

## CI (`.github/workflows/ci.yml`)

Required checks for `main` (the ruleset, read 21 Dec 2026): `core-tests`, `app-windows`. `app-macos` is not required and does
not run on pull requests, only on pushes to `main` and by hand. `clippy` and `rustfmt` are informational.

- **changes**: decides whether code changed. Docs-only PRs are those where every file matches `^(docs/|memory/|brand/|[^/]+\.md$)`.
  Its output `code` is `false` only for docs-only PRs. Other values, including empty, mean "build everything".
- **core-tests** (Linux, needs no GPU): `cargo test --release -p terrane_core` (this runs the boundary guard), `cargo test
  --release -p orvale_core` (settings file and version), a check that `terrane_core` has no dependencies (`cargo tree`), and
  `cargo run --release -p terrane_core --bin worldmap -- 7 ci-maps` (the world map from seed 7 runs).
- **app-windows** and **app-macos**: `cargo build --release -p orvale_game -p orvale_launcher --locked`, then `cargo test
  --release -p orvale_core -p orvale_launcher --locked`. Skipped for docs-only PRs (a skipped job counts as passing).
- **clippy**: `cargo clippy -p terrane_core --release --all-targets -- -D warnings`, on Rust 1.97.0 (pinned in `ci.yml`).
- **rustfmt**: `sh tools/fmt_new.sh HEAD^1`, which fails only for files the change newly leaves unformatted.
- Never add `paths-ignore` to the whole workflow: the required checks would never report (PITFALLS, "Repo and parallel threads").

## The auto-update workflow (removed 9 Dec 2026)

After each push to `main`, merges `main` into every open, non-draft PR with auto-merge on, using the `UPDATE_BRANCH_TOKEN`
secret (a fine-grained token; `GITHUB_TOKEN` cannot start new runs). A PR that conflicts cannot be updated and reports an error
naming the PR. Setup and the one-time steps are in `docs/workflow/update-rule-setup.md`.

## Boundary guard (`crates/terrane_core/tests/boundaries.rs`)

- Scans the engine crates (`terrane_core`, `terrane_app`, `terrane_ui`, `terrane_props`) for the word "orvale" (any case).
- `KNOWN_BREAKS` lists the engine files that still name the game. A new file that names the game fails `core-tests`. A
  listed file that stops naming it must come off the list. The list may only shrink.
- Adding a line needs a decision file first. Read the live list, not a count in a doc.

## Scripts and tools

Repository root:
- `scripts/update_and_run.bat` (Windows, the PC): `git switch main` in its folder, pulls, builds unless the build stamp equals `HEAD`
  and the launcher exists, then starts the launcher. Run only in `C:\dev\Orvale`, never a worktree.
- `scripts/update_and_run.sh` and `scripts/update_and_run.command` (macOS and Linux): pull and build (no stamp, always builds).
- `Orvale.command` (macOS double-click), `Orvale.vbs` and `scripts/run.bat` (Windows starters; `scripts/run.bat` ends in `pause`, so set
  `TERRANE_NOPAUSE=1` for automated runs).
- `tools/memory_index.sh decisions|sessions <keyword>`: lists decision and session logs, one line each, so you find the few
  that touch your area. `tools/make_shortcut.ps1`: a Windows shortcut helper.
- `brand/`: logos and the look mockups (`brand/boards/Orvale-look.dc.html`, `brand/boards/Terrane.dc.html`, icon sets).
- `reference/`, `Cargo.lock`, `README.md`.

Developer binaries (run with `cargo run --release -p <crate> --bin <name> -- <args>`):

| Crate | Binary | What it does |
| --- | --- | --- |
| `terrane_core` | `bench` | generate and mesh the view, timed (seed as arg) |
| `terrane_core` | `parbench` | the batched build the app runs, per thread count |
| `terrane_core` | `cachebench` | cold and warm loads with the gen cache; must match |
| `terrane_core` | `regionbench` | flush cost and bytes; reopen check |
| `terrane_core` | `cullcount` | faces drawn per view and how many face away |
| `terrane_core` | `lodsheet`, `treesheet`, `foliagesheet`, `worldmap` | PNG pictures of the generator's output |
| `terrane_props` | `propbench` | prop draw cost, no GPU |
| `orvale` | `digest` | one digest per seed; compare before and after a world change |
| `orvale` | `placebench` | ground-plant placement cost per chunk |
| `orvale` | `spritebench`, `spritesheet`, `villagesheet` | sprite cost and pictures |
| `orvale` (example) | `sound_wavs` | writes the procedural clips for listening |

## Environment variables (`TERRANE_*`)

Set on the command line or by the launcher. Grouped by use. The capture variables are also in
`rendering/capture-and-profiling.md`.

| Variable | Read in | Effect |
| --- | --- | --- |
| `TERRANE_CAPTURE` | `crates/terrane_app/src/capture.rs` | Headless capture: preset list or script file |
| `TERRANE_CAPTURE_SIZE` | `capture.rs` | Picture size `WxH` (default 1280x720) |
| `TERRANE_CAPTURE_HOLD` | `capture.rs` | Seconds to hold each pose after the world answers |
| `TERRANE_CAPTURE_NOIMAGE` | `capture.rs` | Time poses without writing pictures |
| `TERRANE_CAPTURE_VSYNC` | `capture.rs` | Vsync during capture (name-inferred; read the source) |
| `TERRANE_FRAME_LOG` | `frame_stats.rs` | File path for the frame-time log |
| `TERRANE_FRAME_LOG_SETTLED` | `frame_stats.rs` | Log only after a streaming-quiet window |
| `TERRANE_GPU_TIME` | `gpu_time.rs` | Per-pass GPU timing (needs `TIMESTAMP_QUERY`) |
| `TERRANE_MESH_THREADS` | `mesher.rs` | Mesh thread count (1 or more). Launcher sets it from the worker threads setting |
| `TERRANE_MEMORY_MB` | `memory.rs` | Chunk budget in MiB. Launcher sets it from the Memory setting |
| `TERRANE_NO_GEN_CACHE` | `gencache.rs` | Turn the generated-chunk cache off |
| `TERRANE_CULL` | `gpu_cull.rs` | `off`, `cpu`, or the default GPU frustum cull |
| `TERRANE_CROSSFADE` | `render/mod.rs` | `off` disables the LOD crossfade (diagnostic) |
| `TERRANE_SORT_OPAQUE` | `pool.rs` | `1` or `on` for nearest-first opaque draws (off by default) |
| `TERRANE_GODRAYS` | `godrays.rs` | `off` disables the screen-space god rays; `low` or `high` (default) sets the samples a pixel |
| `TERRANE_MENU_THEME` | `menu/liquid.rs` | `glass` for liquid-glass menus (default stone) |
| `TERRANE_ICON_SHEET` | `hud/model.rs` | File path; writes all item icons into one sheet |
| `TERRANE_TITLE_YAW`, `TERRANE_INTRO_AT`, `TERRANE_MORPH_AT`, `TERRANE_MORPH_FROM` | menu and title code | Timing and angle for title and menu captures (read the source for units) |
| `TERRANE_NOPAUSE` | `scripts/run.bat` | Skip its final `pause` |

The full list with every preset and script line is `docs/REFERENCE.md`. When you add a variable, add it to that file, to
the table above, and to the file that reads it.

## How to test the tooling itself

- `cargo test --release -p terrane_core --test boundaries` before you push. It is the guard CI runs.
- `cargo fmt --all -- --check` and `cargo clippy -p terrane_core --release --all-targets` on your own branch.
- `cargo run --release -p terrane_core --bin worldmap -- 7 ci-maps` (the CI map step), then delete the output folder before
  you commit.

## Related decisions

- `memory/decisions/2026/2026-12-04-ready-prs-auto-merge.md`: open PRs ready, with squash auto-merge on at once.
- `memory/decisions/2026/2026-12-04-pr-current-with-main.md`: PRs must contain the latest `main`.
- `memory/decisions/2026/2026-12-04-workflow-overhaul.md`: the read map, the search tool and archived session logs.
- `memory/decisions/2026/2026-12-04-engine-game-split.md`: the boundary guard's plan (planned).
- `docs/WORKFLOW.md` and `docs/GITHUB_SETUP.md`.
