# Module map: where the code is, by area

Checked against `main` at `9bee40c` (6 Dec 2026) by listing the folders and `lib.rs`/`main.rs` module lists. Paths are
exact. Entry points are the `main` functions and `lib.rs` module lists, so the rest is found by the names below. Owning
plan is my best match by name, not checked against the plans: find the plan's "Owned files" section before you edit, because a
plan can name files that have moved since it was written. The `orvale/` paths in older plans mean `crates/orvale_core/`.

Newer files are not all here: `sh tools/module_map.sh <word>` lists every Rust file with its header line, straight from the code.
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
| Player, creatures and camera | `player.rs`, `entity.rs` (creature bodies: collision, step-up, ledge probe), `camera.rs`, `ray.rs` | `animation-characters.md` |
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
| Crowds of figures | `crowd.rs` (two-level models, culling, blob shadows, health bars and damage numbers) | `docs/game/CREATURES.md` |

## Game: `crates/orvale_core/src`

| Area | Key files | Owning plan (by name) |
| --- | --- | --- |
| Items and recipes | `hub/viewer.rs` (recipe viewer data: search, Made, Used, Raw), `gameplay/` (`item.rs`, `recipe.rs`, `loot.rs`, `rarity.rs`, `reforge.rs`, `enchant.rs`, `tip.rs`, `inventory.rs`, `slots.rs`, `kind.rs`, `data.rs`, `pipeline.rs`); `catalog.rs`, `item_look.rs`, `item_forge.rs` | `systems-mechanics.md`, `skill-stats.md` |
| Stats and actions | `gameplay/stat.rs`, `gameplay/action.rs`, `gameplay/profile.rs`, `gameplay/effect.rs`, `gameplay/rng.rs` | `skill-stats.md`, `systems-mechanics.md` |
| Button line | `buttons/` (`layout.rs`, `look.rs`, `perks.rs`, `save.rs`, `sidebar.rs`, `tracks.rs`) | `button-hub-v2.md` |
| Hub data | `hub/mod.rs`, `hub/sprites.rs` | `menus-ui.md` (Hearthbook, MU-9) |
| Breaking, mining, modes | `breaking.rs`, `mining.rs`, `mode.rs`, `placement.rs`, `blocks.rs` | `skill-areas.md` |
| Village, spawn, seasons, sea | `village.rs`, `ground.rs`, `seasons.rs`, `sea_props.rs`, `biome_names.rs` | `world-immersion.md`, `skill-areas.md` |
| Character and figure | `character.rs`, `character_fx.rs` | `animation-characters.md` |
| Save and settings | `save/` (`codec.rs`, `store.rs`), `settings.rs`, `memory.rs`, `history.rs`, `changelog.rs`, `version.rs` | `stability-next.md` |
| Sound | `sound/` (`synth.rs`, `playback.rs`, `limit.rs`) | `world-immersion.md` |
| Music | `music/` (`tracks.rs` the compositions, `score.rs` arranger, `engine.rs` instruments, `stream.rs` output thread) | `memory/decisions/2026/2026-12-13-music-score.md` |
| Look and palette | `palette.rs`, `theme.rs`, `sky_look.rs`, `sprites.rs`, `icon.rs`, `notice.rs` | `menus-ui.md` |
| Update | `update.rs`, `start_error.rs` | `launcher-devtools.md` |
| Creatures | `creatures/` (`mod.rs` world and herds, `sheep.rs` AI, `spawn.rs` herd slots, `look.rs` models and poses, `damage.rs` hit formula); engine side `terrane_core::entity` (bodies, collision, ledge probe) | `docs/game/CREATURES.md` |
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
| CI and workflows | `.github/workflows/ci.yml` (jobs `core-tests`, `app-windows`, `app-macos`, `changes`), `tag-main.yml`, `benches.yml` | none (`docs/WORKFLOW.md` §9) |
| Scripts | `scripts/run.bat`, `scripts/update_and_run.bat`, `scripts/update_and_run.sh`; `Orvale.vbs`, `Orvale.command` at root | none |

## Added 10 Dec 2026: where the newest systems live

Checked by listing the files on `main` at c7b50cf. Each system's doc says how it works and what is not checked.

| System | Key files | Doc |
| --- | --- | --- |
| Connected ground (`TERRANE_BLEND`) | `crates/terrane_core/src/blend.rs` (`top_fringe`, `face_fringe`), `crates/terrane_app/src/block_art.rs` (switch), `mesher.rs`, `pool.rs`, `worker.rs` | `docs/engine/GROUND_BLEND.md` |
| Icon set (14 by 14 glyphs) | `crates/orvale_core/src/glyphs.rs` (`GLYPHS`, `glyph`), `crates/terrane_app/src/menu/sprite.rs` (`draw_mono`), `stats.rs` (`Stat::icon`) | `docs/game/ICONS_AND_TEXT.md` |
| Jersey 10 numbers | `crates/orvale_shell/src/theme.rs` (`FONT_NUMBERS`), `crates/terrane_app/src/menu/look.rs` (`number_font`), `menu/tooltip.rs` (`AMOUNT_SIZE`) | `docs/game/ICONS_AND_TEXT.md` |
| Chat palette and `&` codes | `crates/orvale_shell/src/chat_palette.rs`, `crates/orvale_game/src/hud_tip.rs` (`paint_tagged`) | `docs/game/ICONS_AND_TEXT.md` |
| Item tooltip (as drawn) | `crates/orvale_game/src/hud_tip.rs` (`item_tip`, `draw_tip`, `header`), `crates/orvale_game/src/hud_tip_frame.rs` (rarity corners and crests, #918), `crates/terrane_app/src/menu/tooltip.rs`, `crates/orvale_core/src/gameplay/tip.rs` (data, optional sections), `gameplay/rarity.rs` | `docs/game/TOOLTIPS_AND_ATTRIBUTES.md` |
| Attributes and profile tiles | `crates/orvale_core/src/profile_page.rs`, `stats.rs`, `crates/orvale_game/src/menu/book/profile.rs` | `docs/game/TOOLTIPS_AND_ATTRIBUTES.md` |
| Collections (store, page) | `crates/orvale_core/src/gameplay/collection.rs`, `hub/collections.rs` | `docs/game/COLLECTIONS_AND_CALENDAR.md` |
| Collection unlock card (#920) | `crates/orvale_core/src/tier_card.rs`, `crates/orvale_game/src/tier_card.rs` | `docs/game/COLLECTIONS_AND_CALENDAR.md` |
| Calendar | `crates/orvale_core/src/calendar.rs`, `crates/orvale_game/src/menu/book/calendar.rs` | `docs/game/COLLECTIONS_AND_CALENDAR.md` |
| Recipes, families, grid | `crates/orvale_core/src/gameplay/recipe.rs`, `recipe_sets.rs`, `slots.rs` (`PACK_CELLS`, `BENCH_CELLS`), `hub/recipes.rs` | `docs/game/RECIPES.md` |
| Recipe viewer and options jump | `crates/orvale_core/src/hub/viewer.rs`, `crates/orvale_game/src/menu/book/viewer.rs`, `menu/recipe_hits.rs`, `crates/terrane_app/src/hud/craft.rs` (`fill_pack`) | `docs/game/RECIPES.md` |
| Pack, Hearthbook and Creative faces | `crates/terrane_app/src/hud/mod.rs` (`Face`), `hud/pack.rs`, `app/frame.rs`, `crates/orvale_game/src/menu/creative.rs` | `docs/game/FACES_AND_BLOCK_MENUS.md` |
| Block menus (chest, furnace) | `crates/orvale_core/src/containers/mod.rs` (`Kind`, `Layout`), `store.rs`, `furnace.rs` | `docs/game/FACES_AND_BLOCK_MENUS.md` |
| Leaves (cards, Fancy, switches) | `crates/terrane_app/src/mesh.rs`, `app/frame.rs` (`TERRANE_LEAF_RAMP`), `crates/orvale_shell/src/settings.rs` (`leaf_quality`) | `docs/game/FOLIAGE.md` (Leaves) |
| Stairs | `crates/orvale_core/src/stairs.rs` | `docs/game/STAIRS.md` |
| Graphics presets | `crates/orvale_shell/src/graphics_preset.rs`, `crates/orvale_launcher/src/graphics.rs` | `docs/kb/tooling/launcher.md` |
| Launch splash | `crates/terrane_app/src/app/splash.rs` (timing), `crates/orvale_game/src/menu/splash.rs` (drawing) | `docs/kb/app/launch-splash.md` |


## Files the sections above do not name (10 Dec 2026)

Found by listing every `src` file and checking its name against this map; the summary is the file's own first `//!` line.

| File | What it says it is |
| --- | --- |
| `crates/orvale_core/src/armour_model.rs` | Armour on the dwarf: each worn piece is built from fine voxels and merged into the dwarf's own rig, so it |
| `crates/orvale_core/src/bin/carpentrybench.rs` | Times the block-state paths of the carpentry set, the work a chunk's mesher does for fences, lanterns and slabs: |
| `crates/orvale_core/src/bin/mapsheet.rs` | Draws the world map from the generator's own chunks, the way the game's map thread does, and times each step. |
| `crates/orvale_core/src/bin/panebench.rs` | Times chunk meshing with glass panes: a full chunk of panes in a lattice (every cell has a neighbour on each side, |
| `crates/orvale_core/src/bin/savebench.rs` | Times the player save codec on a realistic player: a full bag, a hotbar, equipment, XP on every stat, press |
| `crates/orvale_core/src/bin/waterfind.rs` | Finds sea columns near the spawn for the water-landing input script: a column whose surface is water at |
| `crates/orvale_core/src/bin/woodfind.rs` | Finds where each species log grows in the generated world, to aim capture shots at a real forest of each wood. |
| `crates/orvale_core/src/biome_entry.rs` | The biome entry card: the popup that names the biome the player has just walked into. This module holds the |
| `crates/orvale_core/src/combat_moves.rs` | The game's arm moves: three-hit sword combo, air slam, slide sweep, crouch stab, guard, and each tool's stroke; which plays for what is held and how the body stands. |
| `crates/orvale_core/src/carpentry.rs` | Carpentry: the slabs and fences of the block table (`blocks::SLABS`, `blocks::FENCES`). |
| `crates/orvale_shell/src/crash_report.rs` | Plain-language crash reports: turns the raw reason the game recorded (`start_error`) or its exit status into a |
| `crates/orvale_core/src/crops.rs` | Crops: a seed planted on tilled dirt grows through stages to wheat (Nathan's farming spec, `docs/plans/farming.md`). |
| `crates/orvale_core/src/door_edits.rs` | Door edits for the world thread: placing a two-cell door, taking the other half with a break, dropping a door whose |
| `crates/orvale_core/src/doors.rs` | Doors of every wood: the table, the art and the props. The rules (shapes, swing, double doors, walking out of a |
| `crates/orvale_core/src/farming.rs` | Farming (the plan is `docs/plans/farming.md`): tilled dirt, whether it is wet, the buckets that carry water, and |
| `crates/orvale_core/src/gameplay/inventory_fuzz.rs` | Randomised checks for the bag, the hotbar, the gear slots, the crafting grid and the ground. |
| `crates/orvale_core/src/gameplay/smelting.rs` | Smelting and alloy recipes, and fuel values, as tables. The furnace block, its menu and its slot rules belong |
| `crates/orvale_core/src/gameplay/workbench.rs` | The Workbench's 3 by 3 grid: the layout the player builds, the output it makes from the bag, and the three |
| `crates/orvale_core/src/health.rs` | The player's health: what hurts it, how it comes back, and what death does. |
| `crates/orvale_core/src/hub/accent.rs` | One accent hue per skill, shared by everything that shows a skill: the Hearthbook slot edge and tint, the |
| `crates/orvale_core/src/hub/skills.rs` | The Hearthbook's Skills page: seven skills, each with its own page of 50 levels. |
| `crates/orvale_core/src/hub/workbench.rs` | The Workbench page's tooltips: what a grid cell, the output and a recommended recipe say when hovered. They reuse |
| `crates/orvale_core/src/logs.rs` | Logs that lie along an axis: the game's part of the axis variants. `blocks::AXIS_LOGS` names each log and its `x` |
| `crates/orvale_core/src/enchant_table.rs` | The enchanting table (model block art) and its floating book: rig, `Book` animation state, table registry, `TERRANE_TABLE_LAB`. Drawn by `App::tables_draw` in `app/frame.rs`. |
| `crates/orvale_core/src/models.rs` | Orvale's model blocks: the lantern first. The engine's rules are in `terrane_core::model` (states, placement, |
| `crates/orvale_core/src/panes.rs` | Glass panes: one block id, a thin see-through sheet that joins its neighbours the way fences do. |
| `crates/orvale_shell/src/patch_notes.rs` | Patch notes in player language, built from merged pull requests. The update feed (`history`) carries each merge |
| `crates/orvale_core/src/save/home.rs` | A world's home point: the place `/home` goes to, set with `/sethome`. One small text file in the world's |
| `crates/orvale_core/src/save/waypoints.rs` | A world's waypoints on disk: `saves/seed_<n>/waypoints.txt`, beside the player save and `home.txt`. The format and the |
| `crates/orvale_core/src/crop_fx.rs` | Crop break feel: `burst` (leaf and seed bits, 14 particles at most), `ripe_glint` and `sample` (the ripe tell, worker `Cmd::Ripe`). Hand freeze: `app/hand.rs` `hit_stop`. Toggle `TERRANE_CROP_FX`. |
| `crates/orvale_core/src/leaf_fall.rs` | Leaves that drop from dense canopy blocks: `sample` (worker, `Cmd::Fall`) and `flake` (the particle, drifting on the wind). Toggle `TERRANE_LEAF_FALL`. |
| `crates/orvale_core/src/ambient_life.rs` | Ambient life: fireflies, sun motes and butterflies as particles (birds and sky leaves removed 15 Dec). `Life::update(&Scene, ground)` each frame; `pool()` is drawn with the other particles. Glue: `app/character.rs` `ambient_life`. Toggle `TERRANE_AMBIENT`. |
| `crates/orvale_core/src/sound/events.rs` | The event table: which game event makes which sound. This is the one place to add a sound for an event. The app |
| `crates/orvale_shell/src/updates.rs` | The Updates screens, shared by the launcher and the game. Both draw from here, so they show the same groups in the |
| `crates/orvale_core/src/waypoint.rs` | Waypoints: named places in a world, each with an icon, a tint, a position and where it shows (the map, the world, or |
| `crates/orvale_game/src/biome_card.rs` | The biome entry card, on Orvale's side. The engine calls the `Game` trait with each biome sample and each capture |
| `crates/orvale_game/src/hud_label_tip.rs` | Label tooltips for UI controls: the creative tabs, the Pack's face buttons and its crafting button. They are drawn |
| `crates/orvale_game/src/hud_tip_bar.rs` | The tooltip progress bar (Nate, 10 Dec): a beveled trapezoid track with a label plate above it and a divider with |
| `crates/orvale_game/src/menu/book/workbench.rs` | The Workbench page: a 3 by 3 crafting grid, an arrow and the output, centred in the page, with the three recipes the |
| `crates/orvale_game/src/menu/credits.rs` | The Credits screen: who made Orvale, what it is built with, and the licences of the fonts it ships. Opened from the |
| `crates/orvale_game/src/menu/icons.rs` | The code-drawn icons. Each one is drawn with lines, polygons and circles in the caller's colour, so the title buttons, |
| `crates/orvale_launcher/src/crash.rs` | The crash card: when the game stopped with an error, say what happened in plain words, give likely fixes, and offer |
| `crates/orvale_launcher/src/panorama.rs` | The launcher's panoramas: a set of pictures of the game itself, baked once per milestone. |
| `crates/terrane_app/src/app/swings.rs` | Plays hinged shapes turning (see `terrane_core::swing`): a shape swings about its hinge in the actor frame while the |
| `crates/terrane_app/src/app/attack.rs` | The arm's keyed moves as the player plays them: the live set, the combo chain, a held guard, a dive waiting for the ground, and the slash trail beats. |
| `crates/terrane_app/src/godrays.rs` | Screen-space god rays: the sun's shafts, drawn as one additive fullscreen pass over the finished frame. The shader |
| `crates/terrane_app/src/gpu_ab.rs` | A/B toggles for the wgpu 30 port's performance suspects. One PC run can compare them. Each reads one |
| `crates/terrane_app/src/hud/frame_graph.rs` | The frame-time history behind the debug plate's graph and its "1% low" reading. |
| `crates/terrane_app/src/hud/health.rs` | The vitals row above the hotbar: three glass panels across the hotbar's width. On the left, a bar at 40% of the |
| `crates/terrane_app/src/hud/hide.rs` | The F1 hide move: each HUD piece slides toward its own screen edge as the move plays, and back again. |
| `crates/terrane_app/src/hud/hotbar.rs` | The hotbar's motion and cell drawing, in terms that name no game. |
| `crates/terrane_app/src/hud/icons.rs` | Small icons drawn from shapes on a 12 by 12 grid, the same each time: a flame, the inventory's bag and the creative grid. |
| `crates/terrane_app/src/hud/stack.rs` | The strip above the hotbar, in one place: the vitals row (health, defence, mana), the shift bar (sprint stamina), |
| `crates/terrane_app/src/hud/streak.rs` | Pickup streaks: the icon and "+N" beside the crosshair, its burst, and the tiny icons flying to the hotbar slot, bag or sack button that took the items. Glue: `Hud::pick_up`, `Hud::show_streaks`. |
| `crates/terrane_app/src/load_log.rs` | The load timeline: when the world finished the nearby chunks and then every chunk in view, in milliseconds from |
| `crates/terrane_app/src/map/render_cache.rs` | The map's rendered tile cache: each drawn tile (256 px RGBA) kept on disk, LZ4-compressed, so a reopen does not |
| `crates/terrane_app/src/map/stress.rs` | Stress test for the map thread, without a window or a GPU. It starts the real map thread on a saved store, then |
| `crates/terrane_app/src/mem_log.rs` | The memory breakdown log. With `TERRANE_MEM_LOG=<path>`, one line goes to that file about every two seconds, |
| `crates/terrane_app/src/menu/scroll.rs` | The scroll pieces every list in the game's menus shares: wheel input that moves a list one row per notch and stops |
| `crates/terrane_app/src/power.rs` | Power source: whether the machine is running on battery, for the battery saver's automatic mode. |
| `crates/terrane_app/src/script_input.rs` | Scripted input: a text file of timed key, mouse, scroll and look steps, state checks and screenshots, |
| `crates/terrane_app/src/sky_half.rs` | Half-resolution sky, behind `TERRANE_SKY_HALF=1` (off by default until benched on the PC). |
| `crates/terrane_app/src/test_fault.rs` | A test fault, for checking the crash reporter on a real machine. `TERRANE_TEST_PANIC` is read once, and the fault |
| `crates/terrane_core/src/art_paint.rs` | The CPU twin of the block shader's pattern code (`pattern`, `pattern_mean` and `surface` in |
| `crates/terrane_core/src/bin/fluidfuzz.rs` | Checks that flowing water settles on small random grids: every cell is checked until nothing is pending, within |
| `crates/terrane_core/src/bin/memwalk.rs` | Long-run memory check for the world core: walks a camera across the endless terrain the way a long flight |
| `crates/terrane_core/src/bin/mouthprobe.rs` | Counts river mouths that meet the sea with a step: `cargo run --release -p terrane_core --bin mouthprobe -- <seed>...`. |
| `crates/terrane_core/src/bin/waterprobe.rs` | Counts water faults round a point: `cargo run --release -p terrane_core --bin waterprobe -- <seed> <x> <z> [radius]`. |
| `crates/terrane_core/src/bounds.rs` | A square limit on the world, centred on the origin. Blocks with `/x/ < half` and `/z/ < half` are inside. The |
| `crates/terrane_core/src/chamfer.rs` | The silhouette of a bevelled plate: a rectangle with its four corners cut at 45 degrees. Plain math, shared by the |
| `crates/terrane_core/src/door.rs` | Door geometry and rules, with no block ids in it. A door is a thin slab hung on one edge of a cell. Its whole state is |
| `crates/terrane_core/src/fluid.rs` | Flowing water. A cell is re-checked from its six neighbours, so the water settles to one state that depends only |
| `crates/terrane_core/src/landform.rs` | Landforms: generic height-field shapes the terrain is built from. Climate fields, terrain styles that read the |
| `crates/terrane_core/src/moves.rs` | Eased, key-posed arm moves (swings, slashes, slams) played on top of the procedural pose, and the combo chain that links them. |
| `crates/terrane_core/src/png.rs` | A minimal PNG writer for the dev tools (the sheet and debug-image tools under `src/bin/` and the game's tools). It writes |
| `crates/terrane_core/src/rivernet.rs` | Rivers as a drainage network. The land is sampled at nodes on a jittered grid `NODE` blocks apart. Each node above |
| `crates/terrane_core/src/swing.rs` | A hinged block swinging between two poses: the shape a renderer draws while a block turns about a vertical axis. |
| `crates/terrane_core/src/toss.rs` | A thrown item's flight: gravity, air drag, collision with solid blocks, bounces and ground friction. |
| `crates/terrane_core/src/trail.rs` | How a trail's ground meets the grass: its width along the route, and the soft edge where path turns to grass. |
| `crates/terrane_props/src/bin/propbench.rs` | Prop draw numbers, no GPU: `cargo run --release -p terrane_props --bin propbench`. |
| `crates/terrane_ui/src/motion.rs` | One motion system for every open, close, slide and reveal in the menus and the HUD. |
| `crates/terrane_ui/src/reveal.rs` | Reveals: how each element of a surface comes in when it opens, and how each word of its text does. |
