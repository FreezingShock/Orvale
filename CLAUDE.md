# Orvale on Terrane: the guide for every thread

Every thread starts here; every PR improves it.
**Orvale** is the game, **Terrane** the engine under it. Repository `FreezingShock/Orvale` (public).

## Start: read this page, then only your row

| Your work | Read (in `docs/pitfalls/`) | `lesson.sh` area |
| --- | --- | --- |
| Build, run, Linux box, dependencies | `build-and-run.md` | build |
| Speed, load time, memory, benches | `timing.md` | timing |
| Capture presets, screenshots | `captures.md` | captures |
| Input scripts | `input-scripts.md` | scripts |
| Menus, HUD, Hearthbook, tooltips, egui | `menus.md` | ui |
| Shaders, light, water, glass, models | `look-and-rendering.md` | look |
| Window loop, threads, player, engine-game boundary | `app-loop.md` | loop |
| Chunks, LOD, edits, saves, streaming | `engine-world-lod-player.md` | engine |
| Generation, biomes, trees, landmarks | `worldgen.md` | worldgen |
| Blocks, items, recipes, drops | `items-and-recipes.md` | items |
| Launcher, updater, releases | `launcher.md` | launcher |
| CI, PRs, docs, tools | `prs-and-ci.md` | repo |

Open a second one only when the job crosses into it.
More files: `grep -n '^| <area>' docs/AREAS.md`; code map `docs/kb/MODULE_MAP.md`. Past choices:
`tools/memory_index.sh decisions|sessions <keyword>`, open two or three. Before these jobs, also read:

- Building or searching: `docs/workflow/read-cheaply.md`. Grep before you read.
- UI, art or an engine helper: `docs/kb/PATTERNS.md`.
- Terrain, placement, paths or detail: `docs/world/PLACEMENT.md`, `DETAIL.md`, `TERRAIN.md`. Add any new rule Nathan
  gives, or a lesson you learn, to them.
- Placing any structure: `docs/world/BUILDING.md`.

## Map

| Path | What |
| --- | --- |
| `crates/terrane_core` | World, generation, meshing, saves. No graphics, no dependencies |
| `crates/terrane_app`, `terrane_ui`, `terrane_props` | Engine window, renderer, UI layer |
| `crates/orvale_core`, `orvale_game`, `orvale_launcher` | Game rules and data, game binary, launcher |
| `docs/` (`docs/INDEX.md`), `memory/`, `tools/` | Docs, decisions and session logs, scripts |

Engine crates never name the game (`docs/engine/BOUNDARY.md`; the guard is `crates/terrane_core/tests/boundaries.rs`).
Never add a file to `KNOWN_BREAKS`.

## Look and reuse

Reuse before you write (`docs/kb/PATTERNS.md`). Colors, type and logo:
`docs/game/ORVALE_LOOK.md` and `brand/`. Change a shared style there, not inside one feature.

## Test and render

Run builds through `tools/quiet.sh <label> <command>`. Fresh Linux box: `sh tools/setup_linux.sh`.

| Changed | Run |
| --- | --- |
| Any Rust | `sh tools/fmt_new.sh`; `cargo clippy -p terrane_core --release --all-targets -- -D warnings`; `cargo test --release -p terrane_core` |
| Game rules | `cargo test --release -p orvale_core` |
| Game, launcher, `terrane_app` | `cargo build --release -p orvale_game -p orvale_launcher --locked`; `cargo test --release -p terrane_app` |
| Anything you can see | `tools/check.sh`; a preset or `tools/snap.sh`, look at the PNG |
| A key or click | A `TERRANE_INPUT` script (`docs/workflow/scripted-input.md`) |
| Docs or workflow | `sh tools/check_drift.sh --strict` |

## Done means

- The rows above ran and passed. Say what you did not run or see; green CI is not "it looks right".
- Speed benched before and after when a feature costs frames or load time; perf work sits behind a toggle.
- A session log `memory/sessions/<YYYY-MM-DD>-<slug>.md`: Made, Verified, Not verified, Next, Lessons.
  A changed rule also gets `memory/decisions/<year>/<date>-<slug>.md` with a `Status:` line.
- Merged, checked on GitHub. Never commit saves, `.env` files, keys or tokens: the repo is public. A render change still needs the PC's GPU check: say pending until it reports.

## Small PRs, no overlap

- One PR, one purpose. If the title needs "and", split it. Aim under about 400 changed lines of code.
- Before you edit and again before you push: `sh tools/overlap.sh` lists open PRs touching your files. Two threads
  never edit one file; ask the coordinator. Folder owners: `docs/workflow/lanes.md`.
- Branch from fresh `origin/main`, open the PR **ready**, turn on squash auto-merge in the same step. `core-tests` and
  `app-windows` must pass; `app-macos` runs after the merge. Never push to `main`. Commands: `docs/workflow/pr-steps.md`.

## Every PR teaches the guide

Write the **Lessons** section of your log as you work, not at the end from memory. CI fails a code PR without it.

- Hit a trap, or looked something up that should have been written down?
  `sh tools/lesson.sh <area> "<title>" "<what happened>" "<do instead>"`, or fix the doc. List it under Lessons.
- Nothing learned? Write `- none: <why>`.
- The script refuses a near-copy, a long line or a full file. Fold, do not pile up: `docs/workflow/retro.md`.
- A wrong or slow step on this page: fix it here, in your PR.

## Fixed points (Nathan changes these, nobody else)

- Owner: Nathan. Lead with the answer, say what is weak, decide technical points and list them.
- One language: Rust, no C++ interop. wgpu pinned to 30, egui 0.38. Check crate versions before naming them.
- Block faces are pixel art made in code (`docs/game/BLOCK_ART.md`). No image textures. Flat palette, grid-snapped
  shadows, fog into sky color, blue-purple shade (never black).
- Blocks for terrain, fine voxels (about 1/10 block) for props and critters. Editing is block scale.
- Generation is deterministic from the seed and independent of chunk load order.
- Landmark plaza at the origin, endless terrain, every other landmark once.
- "Orvale look" (formerly Farcairn): sunset palette, Marcellus and Spectral, cairn mark.
- @cezoram_ clips are for mood only: copy no characters or assets, never commit the frames.
- Windows and Mac must build. PC checkout `C:\dev\Orvale` stays on `main`; work in a worktree.
- Order of work: `docs/game/PRIORITIES.md`. Performance never drops when a feature is added.
