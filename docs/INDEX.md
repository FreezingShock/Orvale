# Start here

Every thread reads four things, in this order, and nothing else until it knows its area:

1. `CLAUDE.md`: rules, fixed points, how changes land.
2. This file: the row for your area (below). Read only that row's files.
3. `PITFALLS.md`: the always-read core (Code, Repo and parallel threads). Its table says which area file to read too.
4. `docs/WORKFLOW.md`: the steps, from branch to hand-back.

Every file in the area row is read on demand, and so is `docs/workflow/read-cheaply.md` (read it when you build or search). How the code works is in `docs/kb/` (one file per
subsystem, listed in `docs/kb/INDEX.md`, read only the file named in your row). The code wins over any doc: if a path has
moved, fix the doc in your PR. Cheap reading and running (grep first, quiet builds): `docs/workflow/read-cheaply.md`.

## Area map

Each row: the files to read for that area (in addition to the four above), the decisions to find by keyword
(`tools/memory_index.sh decisions <keyword>`), and what to run before merge.

| Area | Read | Decisions (keyword) | Before merge |
| --- | --- | --- | --- |
| Engine rendering: shaders, sky, shadows, glass, water | `docs/kb/rendering/pipeline.md`, `docs/engine/APP_STRUCTURE.md`, `docs/pitfalls/look-and-rendering.md`, `docs/engine/GROUND_BLEND.md` (connected ground, `TERRANE_BLEND`) | shadow, sky, light, glass, crossfade, blend | Capture presets, look at the PNGs; PC run after merge (GPU-only bugs) |
| Trees, grass, plants, props, leaves | `docs/kb/rendering/props-grass-leaves.md`, `docs/game/FOLIAGE.md`, `docs/game/TREES.md`, `docs/engine/FINE_VOXELS.md`, `docs/pitfalls/worldgen.md` | tree, grass, plant, prop, meadow, leaves | `plants_*` presets; `propbench` for cost |
| Worldgen, biomes, terrain | `docs/kb/engine/worldgen.md`, `docs/kb/engine/determinism-and-gencache.md`, `docs/engine/WORLDGEN.md`, `docs/pitfalls/worldgen.md` | biome, terrain, ocean, salt | `cargo test --release -p terrane_core`; digests for seeds 7, 2026, 1 if the world must not change |
| Chunks, LOD, streaming, edits | `docs/kb/engine/world-and-chunks.md`, `docs/kb/rendering/lod-and-culling.md`, `docs/engine/PERFORMANCE.md`, `docs/pitfalls/engine-world-lod-player.md` | lod, streaming, edit, delta, chunk-cache | Core tests; `bench` and `parbench` with core count and seed written down |
| Saves and settings | `docs/kb/engine/saves.md`, `docs/kb/game/player-save-and-settings.md`, `docs/game/SAVES.md` | save, region, settings | Core tests; save round-trip tests in `orvale_core` |
| Spawn village, plaza, seasons, sea | `docs/kb/game/village-seasons-sea.md`, `docs/game/VILLAGE.md`, `docs/pitfalls/worldgen.md` | village, spawn, plaza, season, sea | Digests if the world must not change; `spawn` and `plaza` presets |
| Menus, Hearthbook, HUD, toasts, chat | `docs/kb/app/menus-and-glass.md`, `docs/kb/app/hud-pack-readout.md`, `docs/kb/app/hearthbook.md`, `docs/kb/app/launch-splash.md`, `docs/game/HEARTHBOOK.md`, `docs/game/TOASTS.md`, `docs/game/PLATE_STYLE.md`, `docs/game/ICONS_AND_TEXT.md`, `docs/game/TOOLTIPS_AND_ATTRIBUTES.md`, `docs/game/FACES_AND_BLOCK_MENUS.md`, `docs/game/COLLECTIONS_AND_CALENDAR.md`, `docs/pitfalls/menus-and-input.md` | menu, hearthbook, hud, pack, chat, toast, tooltip, icon, collection, calendar, splash | Menu presets; `cargo test --release -p terrane_app` |
| Breaking, items, crafting, modes | `docs/kb/game/breaking-modes-mining.md`, `docs/kb/game/items-recipes-loot.md`, `docs/pitfalls/items-and-recipes.md` (block table too), `docs/game/GAME.md`, `docs/game/RECIPES.md`, `docs/game/STAIRS.md` | breaking, item, craft, recipe, mode, loot, stair | `cargo test --release -p orvale_core`; every recipe ingredient needs a drop source |
| Stats and buttons | `docs/kb/game/stats-and-buttons.md`, `docs/game/BUTTONS.md` | stat, button, skill | `cargo test --release -p orvale_core` |
| Player, character, dwarf, sound | `docs/kb/game/character-and-sound.md`, `docs/kb/engine/player-camera-picking.md`, `docs/pitfalls/engine-world-lod-player.md` | player, dwarf, sound, footstep | Character capture presets; sound is not heard by CI |
| Window loop, input, threads | `docs/kb/app/window-loop-and-threads.md`, `docs/engine/APP_STRUCTURE.md`, `docs/workflow/scripted-input.md` (scripted input) | loop, input, thread, pacing, script | `cargo test --release -p terrane_app`; frame log settled; an input script in `docs/workflow/input-scripts/` when the change touches a key or click |
| Launcher and updater | `docs/kb/tooling/launcher.md`, `docs/workflow/screenshots-and-machines.md` (machines) | launcher | Build the launcher; PC run of `scripts/update_and_run.bat` after merge |
| Engine and game boundary | `docs/engine/APP_STRUCTURE.md`, `docs/kb/tooling/ci-tools-and-env.md` | engine-game-split, game-seam, menus-to-orvale-game | `core-tests` runs the boundary guard (`crates/terrane_core/tests/boundaries.rs`) |
| Look, palette, brand | `docs/game/ORVALE_LOOK.md`, `docs/game/BRAND_DIRECTIONS.md`, `docs/pitfalls/look-and-rendering.md`, `brand/` | orvale-look, rustic-look, palette | Capture presets; the Orvale look, never the old name in new text |
| Workflow, CI, GitHub | `docs/WORKFLOW.md`, `docs/pitfalls/prs-and-ci.md`, `docs/workflow/update-rule-setup.md`, `docs/GITHUB_SETUP.md`, `docs/kb/tooling/ci-tools-and-env.md` | ready-prs-auto-merge, pc-checkout-on-main, workflow, up-to-date | Docs-only PRs skip the app builds; check the required checks at the end |

## Before you write new code, and after a merge

- Reusing an existing piece (tooltip, plate, motion, look, digest, capture): `docs/kb/PATTERNS.md`. Check it before you write a painter or a helper.
- After a merge, five questions and one line per lesson: `docs/workflow/retro.md`, with `tools/lesson.sh`.
- Drift (stale paths, a second tooltip painter, the old name, a decision with no Status): `sh tools/check_drift.sh`. CI runs it in `core-tests`, so a new problem fails the PR.

## Finding the rest

- Module map (crate, key files and entry points per area): `docs/kb/MODULE_MAP.md`. Read it when you need to find code.
- Lane table (who owns which folders): `docs/workflow/lanes.md`.


```sh
tools/memory_index.sh decisions <keyword>   # decision files whose name, status, title or text match
tools/memory_index.sh sessions <keyword>    # session logs, newest first, archive included
```

On the PC in PowerShell: `Select-String -Path memory\decisions\*.md -Pattern <keyword> -List`.

Read the matching files. Do not read the whole folder. Session logs older than two days are in `memory/sessions/archive/`.

## Reference and history

- `docs/REFERENCE.md`: every `TERRANE_*` variable, capture preset, bench tool and constant. Read it when you need a name.
- `memory/archive/DECISIONS.md` and `memory/archive/SESSION_LOG.md`: frozen history. Read, never append.
- `docs/audits/AUDIT_*.md`: audits. They record what was found on their date, not the current state. Index with "read instead" pointers: `docs/audits/README.md`.
- The engine-game split has stages S0 to S5 (`memory/decisions/2026/2026-12-04-engine-game-split.md`). The live list of files
  that still name the game is `KNOWN_BREAKS` in `crates/terrane_core/tests/boundaries.rs`.
- Priorities are not kept in this repo. Ask the coordinator, or read the Next section of the newest session log for your area.
