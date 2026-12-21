# Codebase knowledge base: start here

These files are for agents (Claude threads). They say what each subsystem does, where it lives in the code, how the
data moves, what breaks it, how it is made fast, and how to test it. They save you from re-reading 66,000 lines of Rust.

Start from `docs/INDEX.md` (the row for your area names the file below). Read `CLAUDE.md` and `PITFALLS.md` (the index, Code and Repo and parallel threads) first, then the one or two
files below that match your task. Then open the code. The code wins over any file here: if a path or name has moved, fix
the file in your PR.

Checked against `main` at `9bee40c` (6 Dec 2026). The module list is in `MODULE_MAP.md`; the subsystem files below were last checked on 5 Dec, so check their names before you rely on them. For a list that cannot go stale, run `sh tools/module_map.sh <word>`. Shared painters and helpers are in `PATTERNS.md`. Lines marked **(inferred)** were worked out from module headers, names and
call sites, not read in full. Check them before you rely on them.

## Rules for these files

- One file per subsystem, all with the same sections: Purpose, Key files and entry points, Data flow, Invariants and
  gotchas, Performance mechanisms and toggles, How to test, Related decisions.
- Cite real paths (`crates/terrane_core/src/world.rs`). Do not paste code. Give function names, not line numbers, because
  line numbers drift.
- Files under `engine/` and `rendering/` describe engine code. Keep game names, UI text and story out of them
  (`docs/engine/BOUNDARY.md`). Say "the game" or "the content" instead.
- Decisions live in `memory/decisions/`, found with `tools/memory_index.sh decisions <keyword>`. Link them, do not copy them.
- A PR that changes a subsystem updates its file here in the same PR.

## The map

| Area | File | What it covers |
| --- | --- | --- |
| Engine | [engine/world-and-chunks.md](engine/world-and-chunks.md) | `World`, chunk storage, the chunk pipeline, shared views, the block grid |
| Engine | [engine/worldgen.md](engine/worldgen.md) | Terrain, climate, biomes, trees, plants hooks, sea, landmarks, salts |
| Engine | [engine/ids-and-blocks.md](engine/ids-and-blocks.md) | Block table, registry, content ids, names versus numbers |
| Engine | [engine/saves.md](engine/saves.md) | Region files (TRN5), edit deltas, plant removal, flush cadence |
| Engine | [engine/determinism-and-gencache.md](engine/determinism-and-gencache.md) | The determinism rule, digests, the generated-chunk disk cache, `generator_version` |
| Engine | [engine/player-camera-picking.md](engine/player-camera-picking.md) | Player body, collision bits, camera orbit, ray picking |
| Engine | [engine/clock-toast-chat-commands.md](engine/clock-toast-chat-commands.md) | Sky clock and calendar, toasts, chat log, typed commands, coordinates |
| Rendering | [rendering/pipeline.md](rendering/pipeline.md) | `Gpu`, pipelines, the frame's passes, shaders, shadows, sky, water, glass, figures |
| Rendering | [rendering/meshing-and-pool.md](rendering/meshing-and-pool.md) | Greedy mesher, quad packing, the worker and mesh threads, vertex pages and records |
| Rendering | [rendering/lod-and-culling.md](rendering/lod-and-culling.md) | Level-of-detail rings, hysteresis, crossfade, frustum culling (CPU and GPU), draw order |
| Rendering | [rendering/props-grass-leaves.md](rendering/props-grass-leaves.md) | Fine-voxel props, `terrane_props`, ground plants, grass colour, leaves |
| Rendering | [rendering/capture-and-profiling.md](rendering/capture-and-profiling.md) | Headless capture, presets, frame log, GPU timing, startup timeline, bench tools |
| App | [app/window-loop-and-threads.md](app/window-loop-and-threads.md) | `App`, the event loop, `Game` seam, the per-frame order, input, startup, pacing, memory |
| App | [app/menus-and-glass.md](app/menus-and-glass.md) | egui layer, the glass and plate looks, title, pause, options, morphs |
| App | [app/hud-pack-readout.md](app/hud-pack-readout.md) | Hotbar, Pack, crafting window, drops, item titles, F3 readout, FPS plate |
| App | [app/launch-splash.md](app/launch-splash.md) | The launch splash |
| App | [app/hearthbook.md](app/hearthbook.md) | The in-game hub menu: its data, pages, storage page, sprites |
| Game | [game/items-recipes-loot.md](game/items-recipes-loot.md) | Items, materials, gear, recipes, drops, rarity, tooltips, item models |
| Game | [game/breaking-modes-mining.md](game/breaking-modes-mining.md) | Break times, held-button mining, game modes, the build palette |
| Game | [game/stats-and-buttons.md](game/stats-and-buttons.md) | The two stat systems (press model and button line), which one is live |
| Game | [game/player-save-and-settings.md](game/player-save-and-settings.md) | Player save text format, atomic writes, the settings file, the ledger |
| Game | [game/village-seasons-sea.md](game/village-seasons-sea.md) | The spawn landmark, the calendar and seasons, seabed props |
| Game | [game/character-and-sound.md](game/character-and-sound.md) | The dwarf figure, its animation rig, effects, procedural sound |
| Tooling | [tooling/launcher.md](tooling/launcher.md) | The launcher: update flow, processes, single instance, worlds list, RAM sizing |
| Tooling | [tooling/installers.md](tooling/installers.md) | The Windows, Mac and Linux installers: publishing to players, the installed-copy updater, where saves go |
| Tooling | [tooling/ci-tools-and-env.md](tooling/ci-tools-and-env.md) | CI jobs, the boundary guard, the auto-update workflow, benches and dev binaries, every `TERRANE_*` variable |

## Crate map in one screen

```
terrane_core     world, chunks, gen, mesh, lod, region saves, gencache, player, camera, sky, toast, chat   (no deps)
terrane_props    fine-voxel prop draw (wgpu), frame plan                                                   (engine)
terrane_ui       egui over the wgpu frame, liquid glass                                                    (engine)
terrane_app      window, renderer, world thread, frame loop, capture, HUD and menu drawing              (engine+game)
orvale_core      game rules and data: blocks, gameplay, buttons, hub data, village, save, settings, sound  (game)
orvale_game      the game binary (named terrane_app.exe), its menus                                       (game)
orvale_launcher  the launcher window                                                                       (tooling)
```

Note: `terrane_app` depends on `orvale_core`, so it still still names the game in some files. The list is `KNOWN_BREAKS` in
`crates/terrane_core/tests/boundaries.rs`. The split is planned in `memory/decisions/2026/2026-12-04-engine-game-split.md`.

## Fast facts every thread uses

- Chunk: 32 x 32 x 32 blocks (`terrane_core::CS`). Level of detail L: a cell is 2^L blocks wide.
- Sea level: `SEA = 47` (water top is 48). Worlds are at most `WORLD_CHUNKS_Y = 10` chunks tall at full detail.
- Mesh quad: one `u64` per greedy rectangle. Vertex on the GPU: 16 bytes.
- Threads: UI thread, one world thread (`worker.rs`), mesh threads (cores minus 2, clamped to 1 to 16).
- Build for the game: `cargo build --release -p orvale_game -p orvale_launcher --locked`. The game exe is `terrane_app.exe`.
- Engine tests: `cargo test --release -p terrane_core`. It includes the boundary guard.
