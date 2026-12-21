# Lanes: who owns which folders

Read this file when you name your lane (`docs/WORKFLOW.md`, section 1, step 5) or when a file you need may belong to another thread.
Paths are current as of 6 Dec 2026 (main `9bee40c`). The game crate is `crates/orvale_core` (renamed from `orvale` on 5 Dec, #356).
Older plans in `docs/plans/` still write `orvale/src/...`; read that as `crates/orvale_core/src/...`.

| Lane | Owns | Shared files: small edit, say so in the PR |
| --- | --- | --- |
| Engine rendering | `crates/terrane_app/src/render/`, `shader.wgsl`, `water.wgsl`, `atmosphere.wgsl`, `actor.wgsl`, `glass.rs`, `crates/terrane_props`, `crates/terrane_ui` | `app/mod.rs`, `render/mod.rs` |
| Worldgen and terrain | `crates/terrane_core/src/` `gen.rs`, `terrain.rs`, `tree.rs`, `foliage.rs`, `plan.rs`, `salt.rs`, `seabed.rs`, `gencache.rs` | `block.rs`, `lib.rs` |
| Chunks, LOD, saves | `crates/terrane_core/src/` `world.rs`, `chunk.rs`, `lod.rs`, `region.rs`, `edit.rs`, `mesh.rs`; `crates/terrane_app/src/` `worker.rs`, `pool.rs`, `mesher.rs` | `worker.rs`, `lib.rs` |
| Player and character | `crates/terrane_core/src/` `player.rs`, `camera.rs`; `crates/terrane_app/src/` `player.rs`, `actor.rs`, `app/character.rs`, `app/hand.rs`; `crates/orvale_core/src/character*.rs` | `app/mod.rs` |
| Menus, Hearthbook, HUD | `crates/orvale_game/src/menu/`, `crates/terrane_app/src/menu/`, `crates/terrane_app/src/hud/`, `crates/orvale_core/src/hub/`, `crates/orvale_core/src/buttons/` | `menu/mod.rs`, `settings.rs` |
| Items, breaking, crafting | `crates/orvale_core/src/gameplay/`, `breaking.rs`, `mining.rs`, `catalog.rs`, `item_look.rs` | `ids.rs`, `blocks.rs` |
| Village and spawn | `crates/orvale_core/src/village.rs`, `sea_props.rs`, `seasons.rs`, `ground.rs` | none |
| Sound | `crates/orvale_core/src/sound/` | `settings.rs` |
| Launcher and updater | `crates/orvale_launcher/`, `crates/orvale_shell/src/update.rs`, `scripts/update_and_run.*`, `scripts/run.bat` | none |
| Tooling, CI, docs | `.github/`, `tools/`, `docs/`, `memory/`, `docs/pitfalls/`, `CLAUDE.md` | `ci.yml`, `CLAUDE.md`, `docs/pitfalls/` |

The module-level map (key files and entry points per area) is `docs/kb/MODULE_MAP.md`.

## Lesson: check file ownership before editing a shared file (9 Dec 2026)

A thread edit to `crates/orvale_core/src/village.rs`, a file the village thread owns, was denied by the permission check. The change needed was one line there. Check the lane above first. If the change belongs to another thread, ask the coordinator for it instead of editing the file.
