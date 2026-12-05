# Start here

Read `CLAUDE.md` first. It has the rules and the fixed points. This page tells you what else to read, and no more.

For how the code works (the subsystems, their entry functions, data flow, invariants, perf toggles and tests), read
`docs/kb/INDEX.md`, then the one file for your area. It is agent reference, not a player guide.
Last checked against `main` on 4 Dec 2026 (the workflow overhaul). If a file here disagrees with the code, the code wins:
fix the file in your PR.

## Read every time (about 15 minutes)

1. `CLAUDE.md`: rules, fixed points, how changes land.
2. `PITFALLS.md`: the section for your area (its index is at the top of the file). Read the **Repo and parallel threads**
   section too, every time.
3. `docs/WORKFLOW.md`: the steps, from branch to hand-back.

Then read only the rows of the table below that match your task.

## Where the code is

| Crate | What it is | Rule |
| --- | --- | --- |
| `crates/terrane_core` | The world: seed, chunks, generation, meshing, LOD, saves, player physics | No dependencies, no graphics, no game names. `cargo test` must pass |
| `crates/terrane_app` | The renderer, window, frame loop, capture mode, menu and HUD code. Becoming a library with a `Game` trait | Still imports `orvale` (see the engine-game split below) |
| `crates/terrane_ui`, `crates/terrane_props` | egui layer; instanced props (grass, flowers, fine voxels) | Already clean of game names |
| `crates/orvale` | Game rules and data: village, palette, breaking, placement, Hearthbook, settings, sound, game modes | Uses the engine through its public API |
| `crates/orvale_game` | The game binary. Its `[[bin]]` is named `terrane_app`, so the game exe is `terrane_app.exe` | Builds with `-p orvale_game` |
| `crates/orvale_launcher` | The launcher window: version, settings, Play | Builds with `-p orvale_launcher` |

## Area map

Each row: the docs to read, the decisions to check (find them with `tools/memory_index.sh decisions <keyword>`), and what
to run or look at before merge.

| Area | Read | Decisions and sessions (keyword) | Before merge |
| --- | --- | --- | --- |
| World generation, biomes, terrain | `docs/engine/WORLDGEN.md`, `docs/engine/ENGINE_NOTES.md` | biome, terrain, ocean, salt | `cargo test --release -p terrane_core`; digests for seeds 7, 2026, 1 if the world must not change (see REFERENCE); the biome checklist in PITFALLS |
| Chunks, LOD, streaming, saves, edits | `docs/engine/PERFORMANCE.md`, `docs/engine/RENDERING_ROADMAP.md` (S and U items) | lod, streaming, edit, delta, chunk-cache | `cargo test --release -p terrane_core`; `bench` and `parbench` with the core count and seed written down |
| Rendering, shadows, sky, light, glass | `docs/engine/APP_STRUCTURE.md`, `docs/engine/REFERENCE_DISSECTION.md`, `docs/game/ORVALE_LOOK.md` | shadow, sky, light, glass, crossfade | Capture presets and look at the PNGs; PC check after merge (GPU-only bugs) |
| Trees, plants, props, foliage | `docs/game/TREES.md`, `docs/game/FOLIAGE.md`, `docs/engine/FINE_VOXELS.md` | tree, grass, plant, prop, meadow | `plants_*` presets; `propbench` for cost |
| Spawn village, plaza, paths | `docs/game/VILLAGE.md` | village, spawn, plaza, landmark | Digests if the world must not change; `spawn` and `plaza` presets |
| Menus, Hearthbook, HUD, toasts | `docs/game/HEARTHBOOK.md`, `docs/game/TOASTS.md`, `docs/game/PLATE_STYLE.md` | menu, hearthbook, hud, pack, chat, toast | Menu presets; `cargo test --release -p terrane_app` (headless menu tests) |
| Breaking, items, crafting, game modes | `docs/game/GAME.md` | breaking, item, craft, recipe, mode, loot | `cargo test --release -p orvale`; a recipe's ingredients need a drop source (PITFALLS) |
| Player, character, dwarf, sound | `docs/game/GAME.md` | player, dwarf, sound, footstep | Capture the character presets; sound is not heard by CI |
| Launcher and updater | `docs/WORKFLOW.md` (machines), `docs/GITHUB_SETUP.md` | launcher | Build the launcher; PC run of `update_and_run.bat` after merge |
| Engine and game boundary | `docs/engine/APP_STRUCTURE.md` | engine-game-split, game-seam, menus-to-orvale-game | `core-tests` runs the boundary guard (`crates/terrane_core/tests/boundaries.rs`) |
| Look, palette, brand | `docs/game/ORVALE_LOOK.md`, `docs/game/BRAND_DIRECTIONS.md`, `brand/` | orvale-look, rustic-look, palette | Capture presets; the Orvale look names, never "Farcairn" in new text |
| Workflow, CI, GitHub | `docs/WORKFLOW.md`, `docs/GITHUB_SETUP.md`, `.github/workflows/ci.yml` | ready-prs-auto-merge, pc-checkout-on-main, workflow | Docs-only PRs skip the app builds; check the required checks at the end |

## Finding the rest

```sh
tools/memory_index.sh decisions <keyword>   # decision files whose name, status, title or text match
tools/memory_index.sh sessions <keyword>    # session logs, newest first, archive included
```

On the PC in PowerShell: `Select-String -Path memory\decisions\*.md -Pattern <keyword> -List`.

Read the matching files. Do not read the whole folder. Sessions from before 4 Dec 2026 are in `memory/sessions/archive/`.

## What is frozen

- `memory/DECISIONS.md` and `memory/SESSION_LOG.md`: history before the one-file-per-entry rule. Read, never append.
- `docs/AUDIT_2026-11.md`: the November audit. It records what was found then, not the current state.
- `backups/app_v1/`: a copy from before the `terrane_app` module split. Do not copy it back over the current files.

## Plans and open work

- The engine-game split (`memory/decisions/2026-12-04-engine-game-split.md`) has the stages S0 to S5. Check which are done
  against `KNOWN_BREAKS` in `crates/terrane_core/tests/boundaries.rs`, which is the live list.
- Priorities are not kept in this repo. Ask the coordinator, or read the Next section of the newest session log for your area.
