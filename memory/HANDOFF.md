# Handoff

Everything a new session needs is in this repo. Nothing important lives only in an old chat.

## The Claude project

- The Claude project is named **Orvale**. Its instructions are the text of `memory/PROJECT_INSTRUCTIONS.md`;
  when that file changes, update the project instructions to match.
- The repo `FreezingShock/Orvale` is the source of truth. Threads read it, not pasted copies.
- Threads follow `docs/WORKFLOW.md`.

## How a working session goes

1. Read `CLAUDE.md`, `PITFALLS.md`, every file in `memory/decisions/`, the newest file in `memory/sessions/`.
2. Branch from a fresh `main`, change code, `cargo test --release -p terrane_core`, build `terrane_app`.
3. Where there is a screen, run the game (`TERRANE_NOPAUSE=1`) and screenshot it.
4. PR with auto-merge. CI checks Windows and macOS builds and the core tests.
5. After the merge the test machine runs `update_and_run.bat` (or `update_and_run.sh` on a Mac) and
   Nathan says what he saw. If the build fails, the errors are in `build_log.txt`.
6. The session's file in `memory/sessions/` goes in the same PR.

## State of things on 30 Nov 2026

- Works: endless generated world, spawn plaza, 7 unique landmarks, 8 biomes, 5 detail levels, streaming, dig, saves.
- `terrane_app` builds on the PC (`build_log.txt` from 29 Nov shows a clean release build) and a save file
  was written at 17:40 on 29 Nov, so the app has run and a dig was saved. Nobody has described what it
  looks like on screen yet.
- Just added, not confirmed by eye: side walls at detail seams, deferred unloading, grid-snapped shadows.
- Fallback if the new renderer misbehaves: copy the two files from `backups/app_v1/` over `crates/terrane_app/src/`.
- Still missing from the reference pack: the clips "Download (8)" and "Download (9)", including the water wheel.

## Where the numbers are

| What | Where |
| --- | --- |
| View distance, level count | `VIEW_RADIUS`, `VIEW_LEVELS` at the top of `terrane_app/src/main.rs` |
| Shadow size, reach, sun direction | `SHADOW_SIZE`, `SHADOW_REACH`, `SUN` in the same place |
| Shadow square size, sky and fog colors | constants at the top of `terrane_app/src/shader.wgsl` |
| Land shape | `base_height` in `terrane_core/src/terrain.rs` |
| Biome rules | `column_with` in the same file |
| Landmark list, ring distances | `terrane_core/src/plan.rs` |
| Landmark shapes | `landmark_block` in `terrane_core/src/gen.rs` |
| Block colors | `terrane_core/src/block.rs` |

## Online artifacts (in Nathan's Claude account)

- Orvale look UI mockups: title, HUD, map and journal, settings. https://claude.ai/artifact/R8GCnFbw9AtmAX51skpFPs.
  Copies in `brand/ui-mockups/`, summary in `docs/game/GAME.md`.
- Voxel Style Lab: browser study of the full look, including water, clouds and rain not yet in the engine. Source copy in `reference/style-lab/`.
- Voxel Engine Blueprint: the long-form design doc. Short form in `docs/engine/ENGINE_NOTES.md`.
- Voxel game brand directions: the three boards. Copies in `brand/`.
