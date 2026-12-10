# Module map: where the code is, by area

Checked against `main` at `9bee40c` (6 Dec 2026) by listing the folders and `lib.rs`/`main.rs` module lists. Paths are
exact. Entry points are the `main` functions and `lib.rs` module lists, so the rest is found by the names below. Owning
plan is my best match by name, not checked against the plans: find the plan's "Owned files" section before you edit, because a
plan can name files that have moved since it was written. The `orvale/` paths in older plans mean `crates/orvale_core/`.

Read this file after `docs/INDEX.md` has sent you here. Read the subsystem file in `docs/kb/` for how the code works.

## Crates and entry points

| Crate (Cargo name) | Path | Entry point | Role |
| --- | --- | --- | --- |
| `terrane_core` | `crates/terrane_core` | `src/lib.rs` (no dependencies) | World, chunks, generation, meshing, LOD, saves, player and camera data. Engine. |
| `terrane_app` | `crates/terrane_app` | `src/lib.rs`; the game binary is built from `orvale_game` | Window, renderer, frame loop, capture, HUD and menu drawing. Engine plus game (depends on `orvale_core`). |
| `terrane_ui` | `crates/terrane_ui` | `src/lib.rs` | egui over the wgpu frame; liquid glass. Engine. |
| `terrane_props` | `crates/terrane_props` | `src/lib.rs` | Instanced fine-voxel props (wgpu). Engine. |
| `orvale_core` | `crates/orvale_core` | `src/lib.rs` | Game rules and data: blocks, gameplay, buttons, hub data, village, save, settings, sound. Game. |
| `orvale_game` | `crates/orvale_game` | `src/main.rs` (`fn main`); exe is named `terrane_app.exe` | The game binary and its menus. Game. |
| `orvale_launcher` | `crates/orvale_launcher` | `src/main.rs` (`fn main`) | Launcher window, update flow, worlds list. Tooling. |

## Engine: `crates/terrane_core/src`

| Area | Key files | Owning plan (by name) |
| --- | --- | --- |
| World and chunks | `world.rs`, `chunk.rs`, `lod.rs`, `mesh.rs`, `edit.rs`, `region.rs`, `coord.rs` | `stability-next.md` |
| Worldgen | `gen.rs`, `terrain.rs`, `tree.rs`, `foliage.rs`, `plan.rs`, `salt.rs`, `seabed.rs`, `noise.rs`, `spring.rs` | `world-immersion.md`, `skill-areas.md` |
| Determinism cache | `gencache.rs` (biome table; exhaustive test) | `stability-next.md` |
| Blocks, ids | `block.rs`, `ids.rs`, `registry.rs`, `content.rs`, `fine.rs` | none |
| Sky, toast, chat, commands | `sky.rs`, `anim.rs`, `toast.rs`, `chat.rs`, `command.rs` | `world-immersion.md`, `menus-ui.md` |
| Player and camera | `player.rs`, `camera.rs`, `ray.rs` | `animation-characters.md` |
| Parallel helpers | `par.rs` | `stability-next.md` |
| Bench and dev binaries | `bin/bench.rs`, `parbench`, `cachebench`, `cullcount`, `foliagesheet`, `lodsheet`, `regionbench`, `treesheet`, `worldmap` | none (`docs/REFERENCE.md`) |

Boundary guard: `crates/terrane_core/tests/boundaries.rs` (`KNOWN_BREAKS`, 36 files on 6 Dec).

## Engine: rendering and app, `crates/terrane_app/src`

| Area | Key files | Owning plan (by name) |
| --- | --- | --- |
| App loop, input, sky glue | `app/mod.rs`, `app/frame.rs`, `app/input.rs`, `app/sky.rs`, `app/character.rs`, `app/hand.rs`, `app/notify.rs`, `app/switcher.rs`, `app/chat_keys.rs` | `menus-ui.md`, `animation-characters.md` |
| Renderer | `render/mod.rs`, `render/setup.rs`, `render/draw.rs`, `render/shadow.rs`; shaders `shader.wgsl`, `water.wgsl`, `atmosphere.wgsl`, `actor.wgsl`, `gpu_cull.wgsl` | `leaves-bushiness.md`, `world-immersion.md` |
| Culling | `cull.rs`, `gpu_cull.rs`, `light_grid.rs` | `stability-next.md` |
| Meshing and threads | `worker.rs` (world thread), `mesher.rs`, `mesh.rs`, `pool.rs`, `pacing.rs`, `frame_stats.rs`, `gpu_time.rs` | `stability-next.md` |
| Capture | `capture.rs` (headless presets; see `docs/REFERENCE.md`) | `W03-pc-gpu-checks.md` |
| Water, glass, ground colour | `water.rs`, `glass.rs`, `ground_color.rs`, `icon_bake.rs` | `world-immersion.md` |
| HUD | `hud/mod.rs`, `hud/model.rs`, `hud/pack.rs`, `hud/craft.rs`, `hud/readout.rs` (F3), `hud/fps.rs`, `hud/item_title.rs`, `hud/preview.rs` | `menus-ui.md`, `launcher-devtools.md` |
| Menu drawing (shared) | `menu/mod.rs`, `menu/liquid.rs`, `menu/look.rs`, `menu/plate.rs`, `menu/widgets.rs` | `menus-ui.md` |
| Memory, settings of run | `memory.rs`, `ram.rs`, `startup.rs`, `seed.rs`, `keys.rs`, `chat.rs` | `launcher-devtools.md` |
| Player data (engine side) | `player.rs`, `actor.rs` | `animation-characters.md` |

## Game: `crates/orvale_core/src`

| Area | Key files | Owning plan (by name) |
| --- | --- | --- |
| Items and recipes | `hub/viewer.rs` (recipe viewer data: search, Made, Used, Raw), `gameplay/` (`item.rs`, `recipe.rs`, `loot.rs`, `rarity.rs`, `reforge.rs`, `tip.rs`, `inventory.rs`, `slots.rs`, `kind.rs`, `data.rs`, `pipeline.rs`); `catalog.rs`, `item_look.rs`, `item_forge.rs` | `systems-mechanics.md`, `skill-stats.md` |
| Stats and actions | `gameplay/stat.rs`, `gameplay/action.rs`, `gameplay/profile.rs`, `gameplay/effect.rs`, `gameplay/rng.rs` | `skill-stats.md`, `systems-mechanics.md` |
| Button line | `buttons/` (`layout.rs`, `look.rs`, `perks.rs`, `save.rs`, `sidebar.rs`, `tracks.rs`) | `button-hub-v2.md` |
| Hub data | `hub/mod.rs`, `hub/sprites.rs` | `menus-ui.md` (Hearthbook, MU-9) |
| Breaking, mining, modes | `breaking.rs`, `mining.rs`, `mode.rs`, `placement.rs`, `blocks.rs` | `skill-areas.md` |
| Village, spawn, seasons, sea | `village.rs`, `ground.rs`, `seasons.rs`, `sea_props.rs`, `biome_names.rs` | `world-immersion.md`, `skill-areas.md` |
| Character and figure | `character.rs`, `character_fx.rs` | `animation-characters.md` |
| Save and settings | `save/` (`codec.rs`, `store.rs`), `settings.rs`, `memory.rs`, `history.rs`, `changelog.rs`, `version.rs` | `stability-next.md` |
| Sound | `sound/` (`synth.rs`, `playback.rs`, `limit.rs`) | `world-immersion.md` |
| Look and palette | `palette.rs`, `theme.rs`, `sky_look.rs`, `sprites.rs`, `icon.rs`, `notice.rs` | `menus-ui.md` |
| Update | `update.rs`, `start_error.rs` | `launcher-devtools.md` |
| Commands | `commands.rs` | none |
| Bench and dev binaries | `bin/digest.rs` (FNV world digests), `placebench.rs`, `spritebench.rs`, `spritesheet.rs`, `villagesheet.rs` | none |

## Game menus and binary: `crates/orvale_game/src`

| Area | Key files | Owning plan (by name) |
| --- | --- | --- |
| Title | `menu/title.rs`, `menu/versions.rs` | `menus-ui.md` |
| Pause | `menu/pause.rs` | `menus-ui.md` |
| Options | `menu/options.rs` | `menus-ui.md` |
| Hearthbook | `crates/orvale_game/src/menu/book.rs`, `crates/terrane_app/src/hud/pack.rs` | `menus-ui.md`, `button-hub-v2.md` |
| Morphs and gallery | `menu/morph.rs`, `menu/gallery.rs`, `menu/mod.rs` | `menus-ui.md` |

## Launcher and tooling

| Area | Key files | Owning plan (by name) |
| --- | --- | --- |
| Launcher | `crates/orvale_launcher/src/` `main.rs`, `ui.rs`, `process.rs`, `single.rs`, `worlds.rs` | `launcher-devtools.md` |
| CI and workflows | `.github/workflows/ci.yml` (jobs `core-tests`, `app-windows`, `app-macos`, `changes`), `update-open-prs.yml` | none (`docs/WORKFLOW.md` §9) |
| Scripts | `scripts/run.bat`, `scripts/update_and_run.bat`, `scripts/update_and_run.sh`; `Orvale.vbs`, `Orvale.command` at root | none |

## Added 10 Dec 2026: where the newest systems live

Checked by listing the files on `main` at c7b50cf. Each system's doc says how it works and what is not checked.

| System | Key files | Doc |
| --- | --- | --- |
| Connected ground (`TERRANE_BLEND`) | `crates/terrane_core/src/blend.rs` (`top_fringe`, `face_fringe`), `crates/terrane_app/src/block_art.rs` (switch), `mesher.rs`, `pool.rs`, `worker.rs` | `docs/engine/GROUND_BLEND.md` |
| Icon set (14 by 14 glyphs) | `crates/orvale_core/src/glyphs.rs` (`GLYPHS`, `glyph`), `crates/terrane_app/src/menu/sprite.rs` (`draw_mono`), `stats.rs` (`Stat::icon`) | `docs/game/ICONS_AND_TEXT.md` |
| Micro 5 numbers | `crates/orvale_core/src/theme.rs` (`FONT_NUMBERS`), `crates/terrane_app/src/menu/look.rs` (`number_font`), `menu/tooltip.rs` (`AMOUNT_SIZE`) | `docs/game/ICONS_AND_TEXT.md` |
| Chat palette and `&` codes | `crates/orvale_core/src/chat_palette.rs`, `crates/orvale_game/src/hud_tip.rs` (`paint_tagged`) | `docs/game/ICONS_AND_TEXT.md` |
| Item tooltip (as drawn) | `crates/orvale_game/src/hud_tip.rs` (`item_tip`, `draw_tip`, `header`), `crates/orvale_game/src/hud_tip_frame.rs` (rarity corners and crests, #918), `crates/terrane_app/src/menu/tooltip.rs`, `crates/orvale_core/src/gameplay/tip.rs` (data, optional sections), `gameplay/rarity.rs` | `docs/game/TOOLTIPS_AND_ATTRIBUTES.md` |
| Attributes and profile tiles | `crates/orvale_core/src/profile_page.rs`, `stats.rs`, `crates/orvale_game/src/menu/book/profile.rs` | `docs/game/TOOLTIPS_AND_ATTRIBUTES.md` |
| Collections (store, page) | `crates/orvale_core/src/gameplay/collection.rs`, `hub/collections.rs` | `docs/game/COLLECTIONS_AND_CALENDAR.md` |
| Collection unlock card (#920) | `crates/orvale_core/src/tier_card.rs`, `crates/orvale_game/src/tier_card.rs` | `docs/game/COLLECTIONS_AND_CALENDAR.md` |
| Calendar | `crates/orvale_core/src/calendar.rs`, `crates/orvale_game/src/menu/book/calendar.rs` | `docs/game/COLLECTIONS_AND_CALENDAR.md` |
| Recipes, families, grid | `crates/orvale_core/src/gameplay/recipe.rs`, `recipe_sets.rs`, `slots.rs` (`PACK_CELLS`, `BENCH_CELLS`), `hub/recipes.rs` | `docs/game/RECIPES.md` |
| Recipe viewer and options jump | `crates/orvale_core/src/hub/viewer.rs`, `crates/orvale_game/src/menu/book/viewer.rs`, `menu/recipe_hits.rs`, `crates/terrane_app/src/hud/craft.rs` (`fill_pack`) | `docs/game/RECIPES.md` |
| Pack, Hearthbook and Creative faces | `crates/terrane_app/src/hud/mod.rs` (`Face`), `hud/pack.rs`, `app/frame.rs`, `crates/orvale_game/src/menu/creative.rs` | `docs/game/FACES_AND_BLOCK_MENUS.md` |
| Block menus (chest, furnace) | `crates/orvale_core/src/containers/mod.rs` (`Kind`, `Layout`), `store.rs`, `furnace.rs` | `docs/game/FACES_AND_BLOCK_MENUS.md` |
| Leaves (cards, Fancy, switches) | `crates/terrane_app/src/mesh.rs`, `app/frame.rs` (`TERRANE_LEAF_RAMP`), `crates/orvale_core/src/settings.rs` (`leaf_quality`) | `docs/game/FOLIAGE.md` (Leaves) |
| Stairs | `crates/orvale_core/src/stairs.rs` | `docs/game/STAIRS.md` |
| Graphics presets | `crates/orvale_core/src/graphics_preset.rs`, `crates/orvale_launcher/src/graphics.rs` | `docs/kb/tooling/launcher.md` |
| Launch splash | `crates/terrane_app/src/app/splash.rs` (timing), `crates/orvale_game/src/menu/splash.rs` (drawing) | `docs/kb/app/launch-splash.md` |
