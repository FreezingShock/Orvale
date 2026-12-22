# Reference: environment variables, capture presets, bench tools

One page to look things up. Each entry names the code that reads it, so you can check it. Last checked 4 Dec 2026
against `main` at `c9f59b6` (#259). The numbers table and the file paths in the sections below were checked in the
workflow overhaul. The environment-variable and preset tables were not re-checked line by line. If an entry here
disagrees with the code, the code is right: fix this file in your PR.

## Where the numbers are

| What | Where |
| --- | --- |
| Default view distance (6 chunks) and detail levels (5) | `Settings::default` in `crates/orvale_shell/src/settings.rs`. Ranges: view 2 to 12, levels 3 to 6 |
| Shadow map size (4096), reach (300 blocks), sun direction | `crates/terrane_app/src/render/shadow.rs` (`SHADOW_SIZE`, `SHADOW_REACH`, `SUN`) |
| Shadow grid (4 blocks) | `SHADOW_GRID` in `crates/terrane_app/src/shader.wgsl` and `water.wgsl` (the shade is duplicated; see docs/pitfalls/look-and-rendering.md) |
| Sky, fog and atmosphere | `crates/terrane_app/src/atmosphere.wgsl` (`FOG_DENSITY` and the sky terms). Shared by `shader.wgsl`, `water.wgsl` and the actor shader |
| Lantern reach | `LAMP_REACH` in `crates/terrane_app/src/shader.wgsl` |
| Land shape | `base_height` in `crates/terrane_core/src/terrain.rs` |
| Biome rules and tree density | `column_with` and `grass_for` in the same file |
| Landmark list and ring distances | `UNIQUE` in `crates/terrane_core/src/plan.rs` (rings at about 600 and 1,300 blocks) |
| Landmark shapes | `landmark_block` in `crates/terrane_core/src/gen.rs` |
| Spawn village (moved out of the engine, S1) | `crates/orvale_core/src/village.rs`; the engine gets it through `SpawnContent` (`terrane_core/src/content.rs`) |
| Block colours | `crates/terrane_core/src/block.rs` |
| Tree species, choice, reach | `crates/terrane_core/src/tree.rs` (`choose`, `MAX_REACH` 6, `MAX_HEIGHT` 18) |
| Chunk size | `CS` (32 blocks) in `crates/terrane_core/src/lib.rs` |
| Ground plants | `crates/orvale_core/src/placement.rs` (rules per biome), `sprites.rs` (templates), `ground.rs` (`PLANTS`) |
| Breaking times and crack stages | `crates/orvale_core/src/breaking.rs` (`break_seconds`, `crack_stage`) |
| Game modes | `crates/orvale_core/src/mode.rs` |
| Default keys | `DEFAULT_KEYS` in `crates/orvale_shell/src/settings.rs` |
| Build palette (1 cobble, 2 glass) | `crates/orvale_core/src/palette.rs` (`SLOTS`) |
| Hearthbook data | `crates/orvale_core/src/hub/` |


## Online artifacts (in Nathan's Claude account; not re-checked in the overhaul)

- Orvale look UI mockups (title, HUD, map and journal, settings): https://claude.ai/artifact/R8GCnFbw9AtmAX51skpFPs.
  Copies in `brand/ui-mockups/`, summary in `docs/game/GAME.md`.
- Hearthbook mockup (main screen layout, 4 Dec): https://claude.ai/artifact/8FVLh2FzAXXd8HvtbyK6Sy.
- Stat and gear loop: https://claude.ai/artifact/14qsSTzbUFaatDso8SLWkm (design doc PR #95 is a draft for Nathan).
- Voxel Style Lab (browser study of the full look): source copy in `reference/style-lab/`.
- Voxel Engine Blueprint (the long-form design doc): short form in `docs/engine/ENGINE_NOTES.md`.
- Voxel game brand directions: copies in `brand/boards/`.
- Missing from the reference pack (30 Nov, not re-checked): the clips "Download (8)" and "Download (9)", including the water wheel.

## Environment variables

Set them in the shell before the app starts. On Windows cmd: `set NAME=value && terrane_app.exe 7`. In PowerShell:
`$env:NAME = 'value'`. On a Mac or Linux shell: `NAME=value cargo run --release -p terrane_app`.

| Variable | Read by | What it does |
| --- | --- | --- |
| `TERRANE_TALL_PLANTS` | `placement.rs` | `off` keeps every plant one block high (no double-tall grass or ferns), for GPU A/B. |
| `TERRANE_LIB_THREADS` | `sprites.rs` | Threads that build the sprite library's meshes at start-up (default: cores, at most 8; `1` builds on one thread as before 17 Dec). Same meshes either way. |
| `TERRANE_CAPTURE` | `app/mod.rs`, `capture.rs` | Turns on capture mode. Value is `preset:a,b,c` for built-in shots, or a path to a script file. See the capture section. The window stays hidden, inactive and never fullscreen, the cursor is never touched, and no input is sent. |
| `TERRANE_CAPTURE_NOIMAGE` | `capture.rs` | Times each pose but writes no picture. Use it to time poses before and after a change. |
| `TERRANE_LEAF_WARM` | `app/frame.rs`, `shader.wgsl` | On by default (Nate, 13 Dec): foliage gets a warmer sky light at dusk and night (leaf only). `0` or `off` turns it off. Pink and red canopies keep their hue. Sheets in `/mnt/project-files/biome-daynight/warm_off.png` and `warm_on.png`. |
| `TERRANE_CAPTURE_UI` | `capture.rs` | Interface-only capture: poses do not wait for the world and the world streams one chunk, so a tooltip, Profile, menu or Hearthbook shot takes seconds (a batch of 3 tooltips: 50 s before, 5 s after on the 4-core cloud box). The panel is identical to the full capture; only the blurred backdrop differs. |
| `TERRANE_CAPTURE_VIEW` | `capture.rs` | Chunks the world streams in a capture (detail 1). An in-game shot that needs only the near ground (`spawn` at `2`: 19 s vs about 45 s). Ignored with `TERRANE_CAPTURE_UI`. |
| `TERRANE_CAPTURE_VIEW=<chunks>[,<levels>]` | `capture.rs` | Now also takes `,<levels>` of coarser rings beyond the full-detail chunks (`4,2`): a horizon for about 3 s a view. |
| `TERRANE_CAPTURE_DIRECT=1` | `app/mod.rs`, `app/frame.rs` | Fast capture mode (set by `tools/snap.sh`): the world starts at the first pose, not the spawn plaza, and a frame takes chunks for up to 1 s (the normal 4 ms budget made a software-GPU view wait for many frames). Prints `saved <file> (at N s, +M s)`. Presets are unaffected when it is off. |
| `TERRANE_CAPTURE_DIM=<id\|key part>` | `app/mod.rs` | With `TERRANE_CAPTURE_DIRECT`: shoot inside a dimension (`1` or `garden`), clear sky, no walk-through needed. |
| `TERRANE_CAPTURE_CROP` | `capture.rs` | `x,y,w,h`: save only that rectangle of the frame. |
| `TERRANE_CAPTURE_HOLD` | `capture.rs` | Seconds to hold each pose after the world answers, drawing every frame without a resync, so the frame log's settle gate can fire (#163). |
| `TERRANE_LANTERN_LAB` | `worker.rs`, `orvale_core/src/models.rs` | Starts a world with no save and a floating platform of every lantern state at x, z about 512, y 180 (`models::lab_cells`). Capture preset `lantern_lab`; place script `docs/workflow/input-scripts/lantern_place.input`. Build `-p orvale_game` for captures: `-p terrane_app` leaves the binary stale. `TERRANE_LANTERN_LAB=stress` adds the light stress field at x 536 to 583 (`models::stress_cells`: 256 standing lanterns, 64 packed, glow stone, a closed cabin with a hearth); preset `lantern_lab_stress`. |
| `TERRANE_CROP_FX` | `app/character.rs` `ripe_tell`, `orvale_core/src/crop_fx.rs` | `off` turns off crop feel: the cut-crop burst, the hand hit-stop on a ripe crop and the ripe sparkle. The drop stream and the +N counter stay. |
| `TERRANE_FARM_LAB` | `worker.rs`, `orvale_core/src/farming.rs` | Starts a world with no save and a floating platform with a water channel and wet and dry tilled rows, at x, z about 1536, 1024 (`farming::lab_cells`). Capture preset `farm_lab` (views `farm_lab_rows`, `farm_lab_channel`, the wheat, barley, carrot and potato stage rows, two ripe fields and the bales: `farming::lab_views`). Build `-p orvale_game` for captures. |
| `TERRANE_DROP_LAB=1` | `orvale_core/src/drop_lab.rs` | Builds a bare stone plate high up at x -1100, z 1024 (top at y 181), the same on every seed. For scripts that throw and pick up items. The `hud_drops*` and `hud_pickup*` presets build it themselves. |
| `TERRANE_CARPENTRY_LAB` | `worker.rs`, `orvale_core/src/carpentry.rs` | Starts a world with no save and a floating platform of every slab and fence at x, z about 1024, y 180 (`carpentry::lab_cells`). Capture preset `carpentry_lab`; place script `docs/workflow/input-scripts/carpentry_place.input`. `TERRANE_CARPENTRY_LAB=stress` builds the stress fixture (`carpentry::stress_cells`, shots in `carpentry_stress.capture`). Build `-p orvale_game` for captures. |
| `TERRANE_CHERRY_BUSHES` | `orvale_core/src/cherry_bush.rs` | `0` grows no wild cherry bushes (`terrane_core::shrubs`); an A/B switch for the generation bench. Placed bushes still grow and pick. Harvest script `docs/workflow/input-scripts/cherry_harvest.input`. |
| `TERRANE_DOOR_LAB` | `worker.rs`, `orvale_core/src/doors.rs` | Starts a world with no save and a floating platform with all eight woods of door, a double door in a wall and an open door, plus 16 painted banners (views `door_lab_banners`, `door_lab_banners_close`) at x, z about 1024, 1100, y 180 (`doors::lab_cells`). Capture preset `door_lab`; swing script `docs/workflow/input-scripts/door_swing.input`. Build `-p orvale_game` for captures. |
| `TERRANE_BED_LAB` | `worker.rs`, `orvale_core/src/beds.rs` | Starts a world with no save and a floating stone platform at x, z about 1024, 1160, y 180: all sixteen colours of bed in two rows, a wall of every wool and a small plank room with a red bed (`beds::lab_cells`). Capture preset `bed_lab`; sleep script `docs/workflow/input-scripts/bed_sleep.input` (needs `cheats = true` in a temp settings file). |
| `TERRANE_SNOW_LAB` | `worker.rs`, `orvale_core/src/snow_layers.rs` | Starts a world with no save and a floating platform at x, z about 1024, 1290, y 180: the seven snow layers and the snow block in a row, and layers resting on a leaf block, beside a slab and on stacks (`snow_layers::lab_cells`). Capture preset `snow_lab` (three views: `snow_layers_lab`, `_close`, `_rest`). |
| `TERRANE_CANDLE_LAB` | `worker.rs`, `orvale_core/src/candles.rs` | Starts a world with no save and a floating cobble platform at x, z about 1536, 1536, y 180: every wax lit four times on a plank table, the natural wax at one to four candles unlit and lit, a row of the dyed waxes at mixed counts, a crowd of 204 lit flames behind the table and a small stone room lit only by its own candles (`candles::lab_cells`). Capture preset `candle_lab` (views `candle_lab_table`, `_stages`, `_close`, `_dyes`, `_crowd`, `_room`, `_room_close`); add `+h=22` for night, `+h=12` for noon. |
| `TERRANE_FLAME_FX` | `flame_fx.rs` | `off` turns the flicker, embers and smoke over lit candles off (the model's own voxel flame stays). Bench: `cargo test --release -p terrane_app --lib flame_fx_bench -- --ignored --nocapture`. |
| `TERRANE_GATEWAY` | `app/gateway.rs` | `0` turns the Hemwheel (hold H) and Thinway conjuring off, for a bench A/B. |
| `TERRANE_GATEWAY_STEP` | `app/gateway.rs` | Steps the wheel and the Thinway this many seconds every frame whatever the pace, to film the conjure frame by frame (scripts `portal_stages.input` and `portal_home.input`, `0.0333`). |
| `TERRANE_DIM_PARK_MS` | `app/travel.rs` | Milliseconds a frame spends putting the next world's chunks on the GPU before a gateway is walked through (default 1.5). `0` uploads them after the walk-in, as before 21 Dec, for an A/B. |
| `TERRANE_TABLE_LAB` | `worker.rs`, `orvale_core/src/enchant_table.rs` | Starts a world with no save and a stone platform at x 512, z 1536, y 180: a row of five enchanting tables and one to walk up to (`=stress`: a hundred more, for timing). Capture preset `table_lab`; scripts `enchant_table_walk.input` (walk toward and away), `enchant_table_open.input` (frame-by-frame open and close, needs `TERRANE_TABLE_STEP=0.1`), `enchant_table_bench.input` (run with and without `TERRANE_TABLE_BOOK=off`). |
| `TERRANE_CONTAINER_LAB` | `worker.rs`, `orvale_core/src/container_lab.rs` | Starts a world with no save and a stone platform at x 512, z 2048, y 180: three furnaces (the middle one lit), a glow stone for scale, and three chests (the middle one open). Capture preset `container_lab` (add `+h=22` for night). From 15 Dec it also holds the 14 ore and ingot storage blocks in a row, the barrels, a ladder on the back wall and the furnaces turned each way (views `container_lab_storage`, `_barrels`, `_ladder`, `_furnace_faces`). From 16 Dec it also holds the chains east of the platform (views `container_lab_chains`, `_chains_up`, `_chains_east`, `_chains_north`). From 17 Dec it also holds the iron bars west of the platform (views `container_lab_bars`, `_bars_run`, `_bars_close`, `_bars_corners`, `_bars_wall`) and close chain views (`_chain_close`, `_chain_hook`). `TERRANE_TABLE_STEP` also steps the chest lids (scripts `chest_lid.input`, `chest_lid_east.input`). |
| `TERRANE_MOBS` | `app/frame.rs` | `0` turns the creatures off (no spawning, no drawing, no AI). Any other value or unset: on. |
| `TERRANE_MOB_LOD` | `terrane_app/src/crowd.rs` | Blocks from the camera where creatures switch to their coarse model (default 22). Set it to `0` to see the coarse model up close in a capture. |
| `TERRANE_GPU_SKIN` | `terrane_app/src/skin.rs` | On by default (`0` = CPU path). Skins figures (creatures, player, props) on the GPU: meshes upload once, a frame sends 784 B of joint matrices per figure instead of ~150 KB of vertices. PC check 13 Dec: images match, no errors. |
| `TERRANE_GPU_PARTICLES` | `terrane_app/src/gpu_particles.rs` | Draws particles and other small boxes (`Frame::cube`/`streak`) as GPU instances: 56 B per box instead of 36 vertices (1,152 B). On by default since 19 Dec; `0` turns it off. Instances opaque boxes only (pixel-identical: depth tested, so order cannot show); `all` also instances see-through boxes (faster, but their blend order against CPU see-through triangles changes, a few pixels on the PC). |
| `TERRANE_CHAR_PROFILE=1` | `terrane_app/src/char_prof.rs` | Off by default. Prints, every 2 s to stderr, the mean and worst milliseconds of each part of the `character` frame span (creatures, villagers, particle pools, overlays, the HUD's drops, the actor upload; `drop:*` splits the drop draw). Use with `TERRANE_DROP_STORM`. |
| `TERRANE_CROWD_BG=0` | `terrane_app/src/crowd.rs` | Creature and villager models are meshed on their own threads at start. `0` goes back to building them in the first frame that draws one (a 55 to 90 ms stall), for a before and after. |
| `TERRANE_LOG_LAB` | `worker.rs`, `orvale_core/src/logs.rs` | Starts a world with no save and a platform at x 1024, y 180, z 1152 with every log in its upright, x and z placements (`logs::lab_cells`). Capture preset `log_lab`. `log_axis` gives one close view per axis of the strip at z 11 (`logs::axis_views`: `log_axis_x` and `log_axis_z`). `log_natural` shows two seed 7 trees with sideways wood (`logs::NATURAL_LOGS`). Build `-p orvale_game` for captures. |
| `TERRANE_CAPTURE_SEARCH` | `app/frame.rs` | The text the `hud_creative_search` preset types in the creative menu's search box (default `stone`). |
| `TERRANE_STATE_TABLES` | `orvale_core/src/carpentry.rs` | `off` goes back to looking fences up by name and sprite ids by hash (the old path), to compare. Default on: one table read per cell. |
| `TERRANE_STATE_SCAN` | `terrane_app/src/mesher.rs` | `full` scans every cell of every chunk for placed props, as before the palette check. Default skips a chunk whose palette holds no marked block. |
| `TERRANE_STATE_CORNERS` | `terrane_app/src/mesher.rs` | `off` leaves out the diagonal-chunk reads that let a fence rail cross a chunk's corner column. Default on. |
| `TERRANE_INPUT` | `script_input.rs`, `app/script.rs` | Scripted input: a path to a script of timed keys, mouse, scroll, look, shots and checks, replayed in the app with the window hidden. See `docs/workflow/scripted-input.md`. Cannot be combined with `TERRANE_CAPTURE`. |
| `TERRANE_PLAY_WORLDS` | `orvale_game/src/menu/title.rs` | Scripted runs: Play on the title goes to the world list. Unset, a scripted Play starts the last world straight away, as before the list existed. |
| `ORVALE_DEMO_WORLDS` | `orvale_game/src/menu/worlds.rs` | Fills an empty saves folder with four demo worlds the first time the list opens, so a capture can show it (`preset:worlds`, `preset:new_world`). |
| `TERRANE_INPUT_OUT` | `app/mod.rs` | Folder for a scripted-input run's PNGs and `report.txt`. Default `captures/input`. |
| `TERRANE_CHARACTER_NAME` | `orvale_game/src/characters.rs` | A name that the character select puts in the name field when New is pressed, for scripted runs (typed text does not reach the field). Create is then enabled. Unset: the field starts empty. |
| `TERRANE_CAPTURE_SIZE` | `capture.rs`, `app/mod.rs` | Picture size for a capture, `WIDTHxHEIGHT` (for example `1440x900`). Default 1280x720. |
| `TERRANE_CAPTURE_VSYNC` | `app/mod.rs` | Capture runs with vsync off so frame times show the work. Set this to keep vsync on. |
| `TERRANE_INTRO_AT` | `app/mod.rs` | Title intro time in seconds for a capture. Unset means the finished intro. |
| `TERRANE_TITLE_YAW` | `app/frame.rs` | Pins the title camera's yaw, in degrees, for a capture. The title camera otherwise turns slowly in place. |
| `TERRANE_MENU_THEME` | `app/mod.rs`, `menu/mod.rs` | Menus are liquid glass by default. `stone` picks the older stone theme. |
| `TERRANE_CULL` | `gpu_cull.rs` | Culling mode: `frustum` (default), `cpu`, or `off`. For tests on any machine. |
| `TERRANE_FRAME_LOG` | `frame_stats.rs` | Path of a file. Writes frame-time percentiles there. Off unless set. |
| `TERRANE_FRAME_LOG_SETTLED` | `frame_stats.rs` | Set to `1`. Writes nothing until a window with no streaming (`quiet=1`) has passed, so the numbers start after loading. Use it with `TERRANE_FRAME_LOG`. |
| `TERRANE_STARS_FAST` | `app/frame.rs`, `atmosphere.wgsl` | On unless `0`. Night sky fast path: skips star cells, constellation figures, galaxy and dust noise and aurora fold noise that cannot change a pixel by a quarter of an 8-bit step. `0` is the old path, for A/B (`scripts/bench_night_sky.ps1`). Audit: `docs/audits/AUDIT_NIGHT_SKY_PERF_2026-12-12.md`. |
| `TERRANE_SKY_DIAG=<mask>` | `app/frame.rs`, `atmosphere.wgsl` | Diagnostic only, changes the picture: drops night sky parts (1 galaxy, 2 star layers, 4 constellations, 8 aurora) so a GPU bench can split their cost (`scripts/bench_night_sky.ps1 -Split`). |
| `TERRANE_GPU_TIME` | `gpu_time.rs` | Unset or `0`: no timer (the plate's GPU row says how to turn it on). `f3`: the timer records only while F3 shows Compact or Full. `1`: it records all run, prints per-pass medians (shadow, cull, terrain, leaves, props, sky, main, water, particles, hand, screen, godrays, post, total) to stderr every 60 frames and appends `gpu_<pass>=..ms` to each `TERRANE_FRAME_LOG` line; prints slow frame phases. Readback is a ring of slots, never waited on. Splitting `main` needs TIMESTAMP_QUERY_INSIDE_PASSES. The egui HUD is not timed. All stderr output goes through a thread of its own (until 12 Dec that thread re-queued every line to itself, so nothing printed). |
| `TERRANE_MESH_THREADS` | `terrane_app/src/mesher.rs` | Number of threads that mesh chunks. Replaces the default (logical cores minus 2, from 1 to 16). For measuring. |
| `TERRANE_UPLOAD_MS` | `app/frame.rs` | Milliseconds a frame may spend taking chunks past the first 48 messages (default 4). For timing loads. |
| `TERRANE_MESH_BACKLOG` | `worker.rs` | Messages the app may have waiting before the world thread stops starting batches (default 2048). For timing loads. |
| `TERRANE_NEAR_THREADS` | `worker.rs` | Threads for batches within 128 blocks of the player; unset, the same as the rest. For timing loads. |
| `TERRANE_BLOCK_ART` | `terrane_app/src/block_art.rs` | `0` or `off` draws every block in its palette colour with no pixel pattern, for before-and-after timings and captures. On by default. |
| `TERRANE_STONE_LAB` | `terrane_app/src/worker.rs` | Any value builds the stone lab (`orvale_core::block_art::stone_lab_cells`: every stone, sand and sandstone block with its slab, stair and a four-block wall run, in rows of six on a platform at 1500, 180, 1500) into a world with no saves. Use with the `stone_lab` presets (`stone_lab_row0` to `row5`). |
| `TERRANE_TERRAIN_LAB` | `terrane_app/src/worker.rs` | Any value builds the terrain lab (`orvale_core::block_art::terrain_lab_cells`: coarse dirt, forest floor, granite, andesite, slate as cubes, bottom slabs and top slabs on a stone platform at 1100, 180, 1100) into a world with no saves. Use with the `terrain_lab` presets. |
| `TERRANE_BLOCK_GALLERY` | `terrane_app/src/worker.rs` | Any value builds the block-art gallery (every block of `orvale_core::block_art::GALLERY` as a 4 by 4 patch, at x 300, y 180, z 300) into a world with no saves. Use with the `block_gallery` presets. |
| `TERRANE_INNER_DEPTH` | `terrane_core/src/mesh.rs` | Set to `2` to keep the inner leaf faces two cells deep, as before #702. Default is 3. For comparing the GPU fill cost of the third layer. |
| Performance options | `orvale_shell/src/settings.rs` | `Settings::perf_env` turns the Options > Performance switches (`godrays`, `sky_half`, `ground_blend`, `block_art`, `gpu_timer`, `worker_threads`) into `TERRANE_GODRAYS`, `TERRANE_SKY_HALF`, `TERRANE_BLEND`, `TERRANE_BLOCK_ART`, `TERRANE_GPU_TIME` and `TERRANE_MESH_THREADS`. `app::run` sets each one that is not already set, once at start, so a variable on the command line wins. |
| `TERRANE_GODRAYS` | `terrane_app/src/godrays.rs` | God ray quality: `off` (no rays, for comparing captures), `low` (16 samples a pixel) or `high` (32, the default). Screen-space, one pass after the water. |
| `TERRANE_WATER` | `terrane_app/src/water.rs` | `low` keeps the old translucent water sheet (no frame copy, refraction or bed light). Anything else is the high path when the surface can be copied. |
| `TERRANE_WATER_SHAFTS` | `terrane_app/src/water.rs` | `off` drops the underwater light shafts. Default strength 1.2. |
| `TERRANE_WATER_MERGE` | `terrane_app/src/water.rs` | `off` keeps one water quad per cell (A/B for the open-water merge; the picture is the same). |
| `TERRANE_WATER_RAMP` | `terrane_app/src/water.rs` | `off` drops the water ramps (`Mesh::water_ramps`): a river two blocks over the sea shows its old wall again. For A/B shots. |
| `TERRANE_WATER_FX` | `terrane_app/src/water_fx.rs` | `off` drops the water particles: spray and mist at falls, splashes, bubbles. |
| `TERRANE_AMBIENT` | `orvale_core/src/ambient_life.rs` | `off`, or a share 0 to 1: fireflies, sun motes, butterflies. Default 1. (Birds and sky leaves were removed 15 Dec.) |
| `TERRANE_LEAF_FALL` | `orvale_core/src/leaf_fall.rs`, `app/character.rs` | `off` stops leaves dropping from dense canopy blocks near the player. Default on. Each flake is a code-made pixel silhouette (cherry blossom, maple leaf, leaf) of tiny cubes. Capture preset `leaf_fall`. |
| `TERRANE_LEAF_FALL_DEMO` | `app/character.rs` | Capture runs only: sets six demo flakes just in front of the camera once, to look at the silhouettes. |
| `TERRANE_LEAF_FALL_LOG` | `app/character.rs`, `worker.rs` | Prints the live flake count (`leaf fall: flakes N cubes M`) on each look, and a sampler tally every 8th sample. Used for headless checks. |
| `TERRANE_LEAF_FALL_GRID` | `worker.rs` | Prints once an x-y block-name grid around the eye (L leaf, g grass, d dirt, W wood, # solid, . air). Used to find canopy the sampler misses. |
| `TERRANE_AMBIENT_RANGE` | `terrane_app/src/app/character.rs` | 0.2 to 1: scales the ring the ambient life spawns in (captures use 0.45 to bring it near the camera). |
| `TERRANE_AMBIENT_LOG` | `terrane_app/src/app/character.rs` | Set: prints the ambient life counts every frame to stderr. |
| `TERRANE_WIND` | `terrane_app/src/wind.rs` | `off` turns off the wind gusts, plant bending round bodies and leaf rattle (plants keep their old fixed sway). `TERRANE_TOUCH=off` turns off only the bending and the rattle. Capture suffixes: `+wind=<0..1.5>`, `+wt=<clock>`, `+push=x_y_z`, `+pushaim` (a body where the picture's middle meets the ground), `+rattle=x_y_z`. |
| `TERRANE_WEATHER` | `terrane_app/src/app/weather.rs` | `off`: no weather at all (clear sky, no rain, snow, wet ground or rainbows), for benching and A/B shots. Rules: `docs/engine/WEATHER.md`. |
| `TERRANE_SNOW_LAYERS` | `terrane_app/src/app/weather.rs`, `worker.rs` | `off`: the weather lays and thaws no snow layer blocks, and the shader's flat settled cover is used alone, as before #snow-layers. Default on: layers fall and thaw near the player (`snowfall` in the worker) and the flat cover is off. |
| `TERRANE_SNOW_SHADER` | `terrane_app/src/app/weather.rs` | `on`: keep the shader's flat settled snow cover on top of the snow layer blocks (the old look, for A/B). |
| `TERRANE_RAIN_COLUMNS` | `terrane_app/src/app/frame.rs` | `off` keeps the weather's sky, fog, wet ground and sound but draws no falling rain or snow (the column pass, `rain.wgsl`). |
| `TERRANE_RAIN_FX` | `terrane_app/src/app/weather.rs` | `off` drops the rain splashes, water rings and the drips under trees (particles). |
| `TERRANE_WATER_LENS` | `terrane_app/src/water.rs` | `off` drops the waterline split and the wet lens after surfacing. |
| `TERRANE_LEAF_SHELLS` | `terrane_app/src/mesh.rs` | `1` brings back the quality-3 inner leaf faces and offset shells. Off by default since 10 Dec (Nate's pick): leaves are holed faces plus angled leaf cards. The tuft experiment after Bushy Leaves Enhanced (Doomed_Artemis, MIT) was removed; see memory/sessions/2026-12-10-leaf-baseline.md. |
| `TERRANE_LEAF_TRIM` | `terrane_app/src/gpu_cull.rs` | Leaf-range trim (default on, GPU culling path): a chunk whose box is more than 49 blocks from the eye draws only its leaf faces; between 29 and 49 blocks, faces and cards; nearer, also the inner planes. `0` draws every chunk's whole leaf range (A/B). |
| `TERRANE_NO_GEN_CACHE` | `terrane_core/src/gencache.rs` | Turns off the generated-chunk cache under `cache/gen`. Use it to time cold generation. |
| `TERRANE_NOPAUSE` | `scripts/run.bat` | Set to `1` so `scripts/run.bat` does not wait at its `pause` line. Needed for automated runs. |
| `TERRANE_MEMORY_MB` | `terrane_app/src/memory.rs` | Chunk memory budget in MiB, set by the launcher from its Memory setting (clamped to 1024 to 32768). Without it, the machine's own budget applies, and on Windows and Linux that is always the full budget. |
| `TERRANE_CROSSFADE` | `terrane_app/src/render/mod.rs` | Set to `off` to send no crossfade boxes, so the shaders blend nothing. Diagnostic only. |
| `TERRANE_LEAVES` | `terrane_app/src/render/draw.rs` | Set to `off` to skip the leaf draw pass (cutout, inner and shell leaves). Diagnostic only, to find which pass owns a seam. Default on. |
| `TERRANE_ICON_SHEET` | `terrane_app/src/hud/model.rs` | A file path. Writes every item icon into one PNG sheet, for looking at by eye. |
| `TERRANE_MORPH_FROM` | `orvale_game/src/menu/mod.rs` | `title` or `pause`: the menu a capture's morph starts from. Default `pause`. |
| `TERRANE_MORPH_AT` | `orvale_game/src/menu/mod.rs` | Seconds into a menu change at which a capture holds the morph still. Unset means at rest. |
| `ORVALE_CONFIG_DIR` | `orvale_shell/src/settings.rs` | A folder that replaces the user's config folder (`%APPDATA%\Orvale`, `~/Library/Application Support/Orvale`) for this process: settings, saved buttons, last error. The launcher's graphics test sets it to `<config>/bench/`, so a test never touches the player's own files. |
| `TERRANE_BENCH_QUICK` | `terrane_core/src/bin/bench.rs` | `1` stops the bench after phase 2 (generate and mesh cost), short enough for callgrind. |
| `ORVALE_THREADS` | `orvale_launcher` (sets it) | The launcher's Worker threads setting. The game does not read it yet (audit 2026-12, finding 20). |
| `ORVALE_CHEATS` | `orvale_launcher` (sets it) | `1` or `0` from the launcher's Allow cheats setting. Not read by the game: the game reads `cheats` from the settings file, and the chat's cheat commands check that (audit 2026-12, finding 19). |
| `ORVALE_RELAUNCH` | `orvale_launcher/src/single.rs` | Set by the launcher when it restarts itself after an update. Internal, not for players. |

### More variables (listed in the 11 Dec 2026 audit)

These were read by the code but missing from the table above. "Default" is what an unset variable gives. Perf toggles stay
off until a PC bench says on (`CLAUDE.md`).

Logs and probes (off unless set):

| Variable | Read by | What it does |
| --- | --- | --- |
| `TERRANE_CHUNK_LOG=<file>` | `pool.rs` | One line per chunk insert: pool clock, assemble window, reveal start and rise. |
| `TERRANE_STREAM_LOG=1` | `worker.rs` | Every 2 s, the wait from a chunk being queued to its batch starting, and each hole an unload opens. |
| `TERRANE_STREAM_CHECK=all\|<names>` | `stream_check.rs` | Windowless streaming check: world thread + real pool along scripted camera paths (spawn, stand, fly34, fly90, flyup, flydown, teleport, zigzag); prints holes, LOD lag, clear times, drops, level switches per 0.1 s check (and how many are ring moves rather than chunk arrivals); writes `stream_check/` coverage maps and CSVs, then exits. `TERRANE_STREAM_VIEW=r,levels`, `TERRANE_STREAM_LEAF`, `TERRANE_STREAM_DEBUG=1` (prints hole samples mid-flight and a coverage-mask census after settling), `TERRANE_STREAM_AT=x,y,z` (start there). Use with `TERRANE_NO_GEN_CACHE=1` for a cold world. |
| `TERRANE_LOAD_LOG=1` | `load_log.rs` | `load <event> t=<ms>ms` lines: near chunks sent (`near_done`), taken by the renderer (`near_in`), then all in view (`all_done`). Opening a listed world prints `load open` and restarts the times. |
| `TERRANE_MEM_LOG=<file>` | `mem_log.rs` | Every 2 s: resident memory, world chunks and bytes, mesh queue, pool pages and GPU bytes (fringe buffers included), live bytes split into leaf share and per level of detail (`pool_leaf_mb`, `pool_lod_mb` lod0/1/2/3/4/5+), generator caches. |
| `TERRANE_MAP_LOG` | `map/mod.rs` | Map feed lag (send to show). |
| `TERRANE_PREP_LOG=1` | `terrane_core/src/world.rs` | Each `World::prepare` prints its split: cache lookup, generation, write, insert. |
| `TERRANE_PIPE_CACHE=<file>` | `render/setup.rs` | A test: loads and saves the Vulkan pipeline cache there (world, leaf, sky, weather, water, actor and line pipelines). Off when unset. |
| `TERRANE_PIPE_OVERLAP=0` | `render/setup.rs` | Turns off the launch overlap: the graphics instance made from the start of the launch, and the screen passes and UI painters built beside the pipelines. |
| `TERRANE_STEP_LOG=1` | `terrane_core/src/player.rs` | One line per step-up attempt: lift, move, drop, taken or not. |
| `TERRANE_SPLASH_LOG=1` | `app/splash.rs` | Each splash state change and chunk count change. |
| `TERRANE_SPLASH_AT=0.3,1.5,fade` | `app/splash.rs` | Saves the real frame at those times, into `TERRANE_SPLASH_OUT` (default `splash-shots`). |
| `TERRANE_SPLASH_OUT=<dir>` | `app/frame.rs` | Folder for `TERRANE_SPLASH_AT` shots. |
| `TERRANE_TEST_PANIC` | `test_fault.rs` | Fires one panic when the window first settles, to check the crash reporter. |

Perf and look A/B toggles:

| Variable | Read by | Default | What it does |
| --- | --- | --- | --- |
| `TERRANE_SURFACE_MEMO=1` | `terrane_core/src/terrain.rs` | off | Per-thread memo of `Terrain::surface`. Fewer instructions, but 4 to 7% slower load on the PC (10 Dec). Same world. |
| `TERRANE_LEAF_INDEXED=0` | `terrane_app/src/leaf_index.rs` | on | Turns OFF indexed leaf quads. By default the leaf part of a chunk is stored four vertices a quad and drawn with a shared index buffer (CPU path and GPU culler both): the pool is about 27% smaller (cloud, seed 7: 568 to 417 MB). Far card thinning uses a per-card key stored in the vertex position's low bits, so the picture is the same in both modes. Limits: docs/audits/AUDIT_LEAF_INDEXED_2026-12-12.md. |
| `TERRANE_LAZY_CARDS=1` | `terrane_app/src/lazy_cards.rs` | off | Leaf cards and inner planes are built only for finest chunks whose box is within 88 blocks of the eye (remesh at 88 in, 112 out). Cloud: 4.2x fewer card and inner quads, pool quads 464 to 230 MB. Pictures equal except which far cards thin (pool-layout hash). Not yet GPU-checked. |
| `TERRANE_POOL_TRIM=0` | `terrane_app/src/pool.rs` | on | Turns off page trim: a pool page (not the first) that has held no chunk for 20 s gives its vertex and fringe buffers back (about 38 MB); the next new page reuses it. On by default since 12 Dec. |
| `TERRANE_POOL_COMPACT=0` | `terrane_app/src/pool.rs` | on | Turns off compaction: a page under three quarters used is emptied into fuller pages while 20% or more of the pages is free space (96 chunks per quarter second, GPU buffer copies), so trim can free it. Look-neutral by design; real GPU check pending. |
| `TERRANE_RING_FROM_CACHE=1` | `terrane_core/src/gen.rs` | off | A column set reads its outer samples (the shore ring) from neighbour sets already built, not fresh. Same world (digests equal); keeps up to 512 surface grids, about 10 MB. |
| `TERRANE_TREE_MEMO=0` | `terrane_core/src/gen.rs` | on | `0` grows every tree again for each chunk it reaches instead of keeping the last grown ones. Same world. |
| `TERRANE_DRY_MEMO=1` | `terrane_core/src/gen.rs` | off | Caches `cell_is_dry` per cell. Same world. |
| `TERRANE_PREP_PAR_COLS=1` | `terrane_core/src/world.rs` | off | Makes the cache column records on the pool threads. Same values. |
| `TERRANE_FAST_HILLS=1` | `terrane_core/src/terrain.rs` | off | Drops the finest hill octave. **Changes the land.** |
| `TERRANE_CLIFFS` | `terrane_core/src/cliffs.rs` | Only with continents on. `off` leaves cliffs as bare columns (bench A/B); `detailed` is the busier style with thin ledges everywhere; unset is a few deep overhangs. |
| `TERRANE_CONTINENTS=on` | `terrane_core/src/continent.rs` | off | Continents and oceans, amplified mountains, calderas, gorges with rock arches, latitude climate (`docs/engine/WORLDGEN.md`). **Changes the land.** |
| `TERRANE_VALLEYS=off` | `terrane_core/src/terrain.rs` | on | Skips carving river and gully valleys down to their graded beds (`landform::carve_valley`). **Changes the land.** |
| `TERRANE_FINE_WATER=1` | `terrane_core/src/gen.rs` | off | Levels 2 and up take the lowest fine ground near the sea exactly, so no coarse cell hides fine water. Costs load time. |
| `TERRANE_EXACT_WATER_DEPTH=1` | `terrane_core/src/seabed.rs` | off | Samples every water-depth corner exactly at coarse levels (the old 5.6G Ir path). |
| `TERRANE_TELEPORT_FILL=urgency` | `worker.rs` | coarse first | Old teleport build order. |
| `TERRANE_COVER=off` | `pool.rs`, `worker.rs` | on | Old streaming: no coverage masks, ring bounds staged level by level (`lod::staged`, 6 s cap), stale chunks kept by `drawn_under`. |
| `TERRANE_SPAWN_FILL=near` | `worker.rs` (`spawn_fill`) | coarse first | First view of a world builds nearest-first, ring by ring (the horizon stays empty until last), instead of like a teleport (`lod::teleport_order`). |
| `TERRANE_PREP_GROUP=off` | `terrane_core/src/world.rs` (`prepare`) | on | Generation handed out chunk by chunk instead of one column stack per thread (stacked chunks then rebuild the same column set on several threads: +42% column work at 16 threads). |
| `TERRANE_AHEAD=off` | `worker.rs` (`Motion`), `lod::urgency_order_ahead` | on | Build order ignores the direction of travel (ground ahead of a flight no longer builds first). |
| `TERRANE_RING_LEAD=off` | `worker.rs` (`Motion::lead`) | on | Rings stay centred on the camera in a fast descent (above 16 blocks/s down they centre 1 s of the descent below it, at most 48 blocks, and recentre when it ends). |
| `TERRANE_BLANK_LAST=off` | `worker.rs` (`blank_last`, `under_blank`) | on | After the first view, chunks under an empty coarser chunk (air, buried ground) no longer build after the rest; beyond 64 blocks of the camera only. |
| `TERRANE_REVEAL_HOLD=on` | `pool.rs` | off | Old reveal: new ground waits up to 3 s for the front (`reveal_delay`, `last_start`) before it shows. |
| `TERRANE_REPLAY_SKIP=off` | `pool.rs` | skip | Plays a reveal over ground already drawn. |
| `TERRANE_SORT_OPAQUE=1` | `pool.rs` | off | Draws opaque chunks nearest first. Off because coplanar faces then flicker with draw order. |
| `TERRANE_GODRAYS_HALF=1` | `render/setup.rs` | off | Godrays at half resolution. Visible edge change (max 24/255): needs Nate's yes. |
| `TERRANE_GODRAYS_COVER=0` | `render/setup.rs` | on | Turns off the quarter-size cloud-cover target the god-ray march reads (look-neutral, max 3/255). |
| `TERRANE_LIGHTING=old` | `look.rs`, `post.rs` | new | The whole 13 Dec lighting overhaul off: every look bit below, the post pass, back to the old math (pair with `TERRANE_GODRAYS_V2=0` for the old rays too). For before/after captures. |
| `TERRANE_NIGHT_DARK=0` | `look.rs` (`Globals.look.x` bit 1) | on | Moonlit night off: the old night ambient (as bright as dusk). On: deep navy ambient that scales with the moon (`Globals.look.y`, full moon brighter than new), a darker night sky and clouds, a cooler moon light. |
| `TERRANE_GOLDEN=0` | `look.rs` (bit 2) | on | Golden hour off: the old low-sun colours. On: hotter, more saturated sun near the horizon, a lilac sky ambient at dawn and dusk, a slight winter cool tint. |
| `TERRANE_LEAF_GLOW=0` | `look.rs` (bit 4), `shader.wgsl` `shade()`, `fine.wgsl` | on | Backlit leaves and seasonal plants off. On: a warm glow when the eye looks toward the sun through leaves (falls with overcast, stops in shadow). |
| `TERRANE_HAZE=0` | `look.rs` (bit 8), `atmosphere.wgsl` `sky_fog` | on | Distance haze off: plain fog. On: moderate aerial haze, warm toward the sun, bluer away. |
| `TERRANE_SHOULDER=0` | `look.rs` (bit 16), `atmosphere.wgsl` | on | Highlight shoulder off. On: a soft knee above 0.82 so bright sun and lamps roll off instead of clipping flat. |
| `TERRANE_WATER_REFLECT=0` | `look.rs` (bit 32), `water.wgsl` `ssr` | on | Water mirrors only the sky. On: screen-space reflections on the high water path: the reflected ray marches the frame copy and depth (20 growing steps, 4 halvings), so banks, trees and houses mirror in lakes and rivers at a glancing look. Only where Fresnel is above 0.04, within 160 blocks, not on poured water; a hit is held to at least 0.38 reflectivity. Things off screen or behind a near object fall back to the sky colour. |
| `TERRANE_GODRAYS_V2=0` | `godrays.rs` | on | Old god rays. V2: quarter-res sky mask (depth and cloud cover, weighted toward the sun), half-res radial march (40 samples, 24 on `TERRANE_GODRAYS=low`), full-res soft composite with warm colour by hour and darker shadow lanes. Strong at dawn and dusk, faint at noon, gone in overcast and rain. |
| `TERRANE_POST=0` | `post.rs`, `post.wgsl` | on | The whole post pass off (bloom and grade). Runs after the hand, before the HUD shapes; needs a copyable surface. |
| `TERRANE_BLOOM=0` | `post.rs` | on | Bloom off (5-level Rgba16Float chain, threshold 0.80, strength 0.11). The grade still runs. |
| `TERRANE_GRADE=0` | `post.rs` | on | Grade off: film S curve, saturation, split tone, night rod shift (warm lantern pixels kept warm), vignette, blue-purple shade floor, dither. |
| `TERRANE_RING=off`, `TERRANE_RING_PIN=<0..1>` | `render/ring.rs` | on | Turns the seed-switch reveal off to measure it; or holds the ring at one size for a capture. |
| `TERRANE_SWITCH=screen` | `render/mod.rs` | assemble | Old screen-space seed-switch ring. |
| `TERRANE_SWITCH_FAST=0`, `TERRANE_SWITCH_PREFETCH=0` | `app/mod.rs` | on | Seed switch: `0` turns off building the plan off the main thread, and starting the next world early. |
| `TERRANE_SWITCH_SEEDS=5,2026,99` | `seed.rs` | random | Random seed picks take the list in turn, for repeatable switch checks. |
| `TERRANE_AO=off` | `app/frame.rs` | on | Flat lighting, for an A/B. |
| `TERRANE_BLOCK_LIGHT=0` | `mesh.rs`, `look.rs` (bit 64) | on | Light sources light the world through the baked flood fill (every source, walls stop it, warm additive pools; `docs/engine/LIGHT.md`). `0`: the 16 nearest lanterns light the terrain per pixel instead. |
| `TERRANE_LIGHT_FLICKER=0` | `look.rs` (bit 128), `atmosphere.wgsl` `light_flicker` | on | The slow fire flicker in the light pools off. |
| `TERRANE_SHAPE_AO=0` | `terrane_core/src/mesh.rs` | on | Turns off ambient occlusion on stairs (shaped faces) and the flat faces of slabs, to compare. Needs smooth lighting on to show. |
| `TERRANE_PROP_AO=0` | `terrane_app/src/mesher.rs`, `terrane_props/src/fine.wgsl` | on | Turns off contact occlusion on model blocks drawn by the prop layer (trapdoors, signs, beds, doors, lanterns) where they touch a solid block. |
| `TERRANE_BLOCK_ART_FAST=1` | `block_art.rs` | off | Pruned Voronoi search in the block patterns. Same pixels. |
| `TERRANE_LAMP_FADE=0` | `render/mod.rs` | fade | Lantern light snaps on and off (old behaviour). |
| `TERRANE_LAMP_FAR=0` | `mesh.rs` | on | Only the finest level's lanterns light the world (old rule). |
| `TERRANE_CARD_STYLE=classic` | `mesh.rs` | soft | Earlier leaf cards (Nate picked soft, 9 Dec). |
| `TERRANE_LEAF_HIDE_FACE=1` | `mesh.rs` | off | Hides the leaf cube face under the cards near the eye (old look). |
| `TERRANE_LEAF_RAMP=1` | `app/frame.rs` | off | Leaf texel grid dissolves across each distance band. |
| `TERRANE_NUMBER_FONT=spectral` | `menu/look.rs` | Jersey 10 | Old number face, for a before and after. |
| `TERRANE_AB_LATENCY=<n>`, `TERRANE_AB_MEMORY=usage`, `TERRANE_AB_NO_INDIRECT=1`, `TERRANE_AB_UI_TIMING=1` | `gpu_ab.rs` | 2, performance, indirect, off | wgpu 30 port suspects. The file says to remove them once the port is measured. |
| `TERRANE_LOW_PRIORITY_WORKERS=1` | `thread_priority.rs` | off | World thread and parallel pool below normal priority (Windows, Linux), for the HUD-stall A/B of 13 Dec. |

Map:

| Variable | Read by | What it does |
| --- | --- | --- |
| `TERRANE_MAP_THREADS=<n>` | `map/mod.rs` | Map worker threads. |
| `TERRANE_MAP_RENDER_CACHE=0` | `map/mod.rs` | Turns the drawn-tile cache off. |
| `TERRANE_MAP_SUMMARY=1` | `map/mod.rs` | Coarse tiles from saved summary cells. Off until the PC bench. |
| `TERRANE_MAP_TEXTURES=<n>` | `map/mod.rs` | Most tile textures kept on the GPU (default 320). |
| `TERRANE_MAP_UPLOADS=<n>` | `map/mod.rs` | Most tile uploads per frame. |
| `TERRANE_PARITY_SPIKES` | `map/stress.rs` | Stress test only: tall one-block features every fifth chunk column. |

Labs and launcher:

| Variable | Read by | What it does |
| --- | --- | --- |
| `TERRANE_CAM_FEEL`, `TERRANE_CAM_TRAUMA`, `TERRANE_CAM_PULL` | `app/frame.rs` | Camera feel (`terrane_core::camfeel`) is off in a capture run unless `TERRANE_CAM_FEEL` is set. In a capture, `TERRANE_CAM_TRAUMA=0..1` holds a shake level and `TERRANE_CAM_PULL=0..1` a bow draw for the view width. |
| `TERRANE_PANE_LAB`, `TERRANE_STAIR_LAB`, `TERRANE_BLEND_LAB` | `worker.rs` | Lab worlds with no save: glass panes, every stair shape and a roof, the ground blend cases. |
| `TERRANE_TIP_DEMO` | `orvale_game/src/hud_tip.rs` | Shows demo tooltips. |
| `TERRANE_CAPTURE_CLEAN=1` | `capture.rs`, set by `orvale_launcher/src/panorama.rs` | No HUD, overlay, chat or sprint bar in captures (the launcher's panorama bake). |

Reading the frame log (`TERRANE_FRAME_LOG` with `TERRANE_FRAME_LOG_SETTLED=1` and `TERRANE_GPU_TIME=1`):
high `cpu_max` with high `recv_max` or `pump_max` means main-thread streaming work. High `present_max` or
`submit_max` with low `cpu_max` means the GPU or the driver. Compare settled lines only.

`TERRANE_CAPTURE_HOLD=<seconds>` (`capture.rs`, from #163): holds each capture pose that long after the world
answers, drawing every frame without a resync, so `TERRANE_FRAME_LOG_SETTLED` can fire. Use it with
`TERRANE_CAPTURE_NOIMAGE` for a timing run.

## Capture mode

Run from the checkout you are testing, built with `--release`:

```powershell
$env:TERRANE_CAPTURE = 'preset:spawn,ring_water,far_view,shadow_close'
.\target\release\terrane_app.exe 7
```

Pictures go to `captures/` under the working folder (git ignores it). The format is in the header of
`crates/terrane_app/src/capture.rs`.

Script file lines (`#` starts a comment):

| Line | Meaning |
| --- | --- |
| `out <folder>` | Where the PNGs go. Default `captures`. |
| `seed <n>` | Starts a new world with that seed before the next pose. |
| `sun x y z` / `sun default` | Sets the sun for the poses after it. |
| `shot <name> x y z yaw pitch` | One frame, saved as `<folder>/<name>.png`. Yaw and pitch are radians. |
| `path <name> <steps> x0 y0 z0 yaw0 pitch0 x1 y1 z1 yaw1 pitch1` | A fly-through, interpolated, named `<name>_000` and so on. |

A preset name can carry `+` parts for the menu or the edit, for example `far_view+pause` (see the comment at
`capture.rs` line 212). Presets are positions on seed 7. A new seed needs its own script.

Built-in presets (from `presets()` and the lists in `capture.rs`):

| Group | Presets |
| --- | --- |
| Menus and HUD | `spawn`, `title`, `pause`, `pause_menu`, `options`, `options_controls` (or `options_keys`), `options_sound`, `options_performance`, `options_interface`, `seed`, `gallery`, `gallery_sliders`, `mode_switcher`, `mode_toast`, `chat_lines`, `chat_box`, `chat_tp`, `toast_stack`, `toast_burst`, `biome_card`, `biome_card_enter`, `block_info`, `block_info_ok`, `block_info_open`, `block_info_change`, `block_info_mark`, `block_info_close`, `block_info_hand`, `block_info_biome` |
| Hearthbook (the Pack's book) | `hud_book`, `hud_book_<page>`, `hud_book_track_<skill>` (`_2` for levels 26 to 50), `hud_book_swap_<percent>` holds the Gear to book swap part-way; `+tipN` or `+tiphead` hold a tooltip. Recipe viewer: `hud_book_recipes`, `hud_book_item_<name>` (`item_plank`, `item_oak_axe`, `item_glass`) with `+q=<words_with_underscores>`, `+stars`, `+tab=made\|used\|raw`, `+card=N`. Reward pages: `hud_book_reward_<material>_<1-5>` (`reward_cobble_2`), `hud_book_reward_level_<skill>_<n>` (`reward_level_farming_5`). Bestiary: `hud_book_bestiary`, `hud_book_bestiary_<family>` (`undead`, `wild`), `hud_book_bestiary_mob_<creature>`, `hud_book_bestiary_milestones`, `hud_book_reward_tier_<creature>_<1-10>`, `hud_book_reward_bestiary_<1-12>`; `tier_card_beast` (the tier-up card); `hud_icons_drops` (every creature drop in the bag) |
| Full HUD | `hud_full`: every HUD piece at once (toast stack, level-up popup, XP bar, hurt vitals, info sidebar with demo gains, a hurt sheep and zombie under their nameplates, chat lines). Take it at `TERRANE_CAPTURE_SIZE` 1280x720, 1920x1080 and 1470x956 to check crowding. |
| Stone lab | `stone_lab` (`stone_lab_row0` ... `row5`; needs `TERRANE_STONE_LAB=1`). Add `+d=36+h=13` for summer noon. |
| Terrain lab | `terrain_lab` (`terrain_lab_front`, `terrain_lab_close`; needs `TERRANE_TERRAIN_LAB=1`). Add `+d=36+h=13` for summer noon. |
| Block art | `block_gallery` (one shot per row of four patches, `block_gallery_0` to `_8`; needs `TERRANE_BLOCK_GALLERY=1`), `block_gallery_wide` (the whole gallery from above). Add `+d=36+h=13` for summer noon. |
| Village and plaza | `plaza`, `stand_plaza`, `village_windows`, `village_flowers` (close on a flower bed: the rose sprites), `night_village`, `noon_village`, `shadow_close`, `leaves`, `leaves_close`, `dwarf_lineup`, `dwarf_lineup_far`, `dwarf_action`, `dwarf_flight`, `dwarf_third_person`, `dwarf_fly_chase`, `dwarf_walk` (8 frames), `dwarf_run` (8 frames), `near_far` (4 frames), `hand_idle` and `hand_swing` (first-person hand, idle and mid-swing), `fps_counter` (the spawn view with the FPS counter on, and the coordinates above it, top left), `fps_compact` (the compact card open under the FPS plate: frame-time graph, lows, CPU, GPU, biome, chunks), `fps_debug` (the same view with the full F3 panel open, two columns, top left, settled: the capture skips the opening motion), `fps_full` (the same as `fps_debug`), `fps_aim` (above the plaza looking down, with the full panel open, so the Target row names a block), `fps_ram` (the full panel open, settled, with the RAM group at the bottom: this process's memory as MiB and GB, its share of the Memory budget and of the system RAM. The budget share shows when the run sets `TERRANE_MEMORY_MB`, for example `4096`; without it the row reads `not set`), `hud_title` (the hotbar with the equipped-item title shown above it), `hud_breath` (under the sea with the breath bar part empty), `hud_chat_box` (the chat box open over the hotbar, for checking the two do not overlap) |
| Held items | `hand_hold_<key>` (first-person hand holding that item or material, its key without `orvale:`, e.g. `hand_hold_verdant_pickaxe`, `hand_hold_diamond`; `grass` and `block` are shorthands), `dwarf_hold` (the lineup holding grass, a block, the axe and a sapling), `dwarf_hold_forge` and `dwarf_hold_forge2` (the lineup east of the plaza tree holding forged tools and materials), `dwarf_hold_hoe` |
| Combat moves | `combat_<set>` and `combat_<set><step>` (five dwarves frozen through one keyed move: wind-up, mid-strike, hit, follow-through, recovery; sets `combo` (steps 1 to 3), `slam`, `sweep`, `stab`, `guard`, `pick`, `axe`, `shovel`, `jab`), add `_kN` for figure N alone, close up. First person: `hand_hold_<item>__<set><step>_sNN` holds the item with that move pinned at NN per cent, slash trail included (e.g. `hand_hold_iron_sword__combo1_s42`) |
| Sword abilities | `ability_<name>_<pct>` (`cleave`, `frostfall`, `wildstep`; pct 0 to 100 of the move), e.g. `ability_frostfall_62`: the dwarf frozen at that point of the ability with its particles simulated up to it, open ground at (-6, 42). `hud_tip_ability`: the Rime Sword's tooltip with its ability line (collapsed) |
| Creatures | `mob_sheep`: five sheep on the plaza (every fleece, two grazing, one shorn), seed 7. `mob_sheep_hurt`: one sheep just hit, with its health bar and a gold crit number. Script: `docs/workflow/input-scripts/sheep_loop.input` (wild herd, shears, Frostfall kill; needs `cheats = true`). `mob_hostiles`: two zombies and two skeletons, one drawing with an arrow in the air (add `+night`). Damage numbers: `TERRANE_DAMAGE_LAB=1` with any HUD preset (for example `hud_tip`) draws a still sheet of hit, crit and hurt numbers at eight ages; script `docs/workflow/input-scripts/damage_numbers.input` hits a zombie live (a software renderer is too slow to catch a crit; check the lab sheet). `mob_fight`: a zombie mid-swing with its bar, a skeleton drawing behind. `mob_bow`: the player's three draw stages in flight with trails, a stuck arrow and a zombie (`docs/game/BOWS.md`; script `bow_draw_fire.input`). Script `docs/workflow/input-scripts/night_fight.input` (skeleton, zombie, sunrise) |
| Rarity mockups | `hud_rarity_<surface>_<look>`: `surface` is `hotbar`, `pack` or `creative`; `look` is `underglow` (`hud_rarity_pack_underglow`; the 12 Dec round's other looks were removed, see `memory/decisions/2026/2026-12-12-rarity-underglow.md`). Each fills bag slots 0 to 6 with one item of each rarity (Common to Divine) and forces that treatment on every slot (`hud::rarity_demo`, `hud::set_rarity_preview`). A plain `hud_rarity_pack` draws `RARITY_LOOK` (`hud/hotbar.rs`). Build `-p orvale_game` for captures. |
| Pickup streak | `hud_pickup_t<ms>`: 30 wheat and 9 logs, `ms` after the last pickup (`t0` the count, `t1230` the wind-up, `t1420` the burst, `t2000` the flight). Exact on any machine. Toggle: `TERRANE_PICKUP_FLY=off` (no burst) |
| Spectator | `spectator_inside` (the eye 2.5 blocks under the plaza paving, inside the terrain; the app sets Spectator for any `spectator_` pose) |
| Edit and breaking | `edit_target`, `edit_break`, `edit_place`, `edit_adventure`, `crack_<n>` (the list has `crack_2`, `crack_5` and `crack_8`; the number sets the break stage, capped at 9) |
| Far terrain | `far_view`, `desert_far`, `terraces`, `ring_water`, `cactus_field`, `cactus_ground`, `cactus_close` (seed 7 desert) |
| Forest edge | `forest_edge` (close, the rim of a wood at seed 7 near (-70, -226)), `forest_edge_wide` (the same rim from higher up) |
| Sea and water | `shore_band`, `waterline`, `sea_high`, `sea_high_noon`, `sea_high_back`, `sea_low`, `shelf_high`, `underwater`, `underwater_up`, `underwater_godrays` |
| Weather | `weather_rain` (the spawn view in spring rain), `weather_storm`, `weather_snow` (winter), `weather_cloudy`, `weather_wet` (clear sky over soaked ground: puddles), `weather_roof` (inside the plaster cottage looking out of its door into the rain), `weather_door` (the cottage front in rain: none under the eaves), `weather_tree` (beside the plaza tree: dry under the canopy), `weather_rainbow` (facing away from the 16:30 sun). Any preset takes `+wx=<rain\|storm\|snow\|cloudy\|clear\|rainbow\|wet>`; captures are clear unless asked. Any preset also takes `+face_sun` (or `+face_sun=<lift>`): turns the camera to the sun, pitched `lift` (default 0.12 rad) under it, for god-ray and backlit-leaf shots. |
| Plants | `tall_meadow`, `tall_pine`, `tall_meadow_vista`, `tall_pine_vista` (double-tall grass and ferns up close), `plants_meadow`, `plants_forest`, `plants_autumn`, `plants_pine`, `plants_highland`, `plants_steppe`, `plants_desert`, `plants_snow`, `grass_variants`, `dry_grass_beach`, `dry_grass_desert`, `red_shrub` (grass model variants and dry ground, 17 Dec) |

Rule (from `docs/WORKFLOW.md`): a PR that changes how the game looks adds a preset for that feature, runs the
presets before merging, and checks the pictures. Look at the pictures yourself. Green CI does not show a look.

## Bench and tool binaries

Run with `cargo run --release -p <crate> --bin <name> -- <args>`.

| Binary | Crate | Use |
| --- | --- | --- |
| `bench` | `terrane_core` | Generating and meshing the chunks in view, one thread. Same view as the app. Args: `[seed]`. |
| `parbench` | `terrane_core` | The batched build the app's world thread runs, at several thread counts. Args: `[seed] [threads,...]`, default `1,2,4,6,8,12,16,24`. Checks every run gives the same faces. |
| `worldmap` | `terrane_core` | Stats and a top-down map of a seed. Args: `[seed] [out dir]`. |
| `hydromap` | `terrane_core` | Water and relief: a 1024 px top-down map (hill shade, water coloured by depth) and the share of water columns 1, 2, 3-5, 6-10 and 11+ deep. Args: `<seed> <x> <z> <blocks per px> <out.ppm>`. `-- strips <seed> <r>` counts one-wide dry strips between waters of one level. `-- stats <seed> <r>`: river nodes, share reaching the sea, pit ends. `-- probe <seed> <x> <z> <r>`: heights, water, river cuts and valley floor round a column. |
| `cachebench` | `terrane_core` | Cold and warm chunk cache timings. |
| `foliagesheet`, `lodsheet`, `treesheet`, `villagesheet` | `terrane_core` | Contact sheets for foliage, levels of detail, trees and the village. |
| `propbench` | `terrane_props` | Prop layer cost. |
| `placebench` | `orvale_core` | Cost of placing plants per chunk (about 6.5 to 6.9 microseconds on the Linux box, 4 Dec). |
| `mobbench` | `orvale_core` | Creature update plus pose cost per frame: 12 sheep, 48 sheep, and a night fight (12 sheep, 6 zombies, 4 skeletons shooting at a player). 4-core cloud box, 12 Dec: 1.6 µs, about 6 to 9 µs, and 3.1 µs a frame on average. |
| `soundbench` | `orvale_core` | Renders every sound clip once (what the start-up warm-up does): clips, MiB, ms on one thread, the five dearest sounds. 12 Dec, 4-core box: 808 clips, 28 MiB, 0.91 s. |
| `spritebench`, `spritesheet` | `orvale_core` | Sprite library timing and a sheet of the templates. |

| `spritebench`, `spritesheet` | `orvale_core` | Sprite library timing and a sheet of the templates. `spritesheet <dir> grass` draws every grass model variant as the world tints it. |
| `grasscensus` | `orvale_core` | Ground-plant audit over seeds 7, 2026, 1: cover, kinds and model variants, vertices per plant and tint error per biome, library size and build time. `grasscensus find <family> [seed] [biome]` finds a dense patch for a capture preset; `GRASSCENSUS_BIOME=<Biome>` adds cost per kind. |
| `digest` | `orvale_core` | One FNV digest per seed (7, 2026, 1) over the chunks around spawn, at three detail levels. Run before and after a change that must not change the world, and compare. |
| `mapsheet` | `orvale_core` | The world map from generated chunks around spawn, as the map thread draws it: `map_full.png`, `map_explored.png` (a walked path, the rest under cloud), `map_far.png` (one level coarser), and timings for summary, raster, downsample, save and load. `-- [seed] [folder] [radius in chunks]`. |

Timing numbers depend on the machine. Record the core count and the seed with any number you quote.

## Tools (`tools/`)

| Tool | Use |
| --- | --- |
| `tools/memory_index.sh decisions [keyword]` | Lists decision files: file, status, title. Keyword matches the name or any line |
| `tools/memory_index.sh sessions [keyword]` | Lists session logs, newest first, archive included: file, title |
| `tools/verify_cloud.sh [--digest] [--tests] [--lint] [--bench] [--callgrind] [--app] [--captures] [--all] [VAR=VALUE ...]` | Cloud half of `docs/audits/VERIFY_PLAN_2026-12-11.md`: digests, test counts, warnings, quads, parbench, callgrind, headless scripts and captures, written to `target/verify/<commit>/summary.txt`. `--compare A B` prints the keys that differ with the % change |
| `tools/make_shortcut.ps1` | Refreshes the Orvale desktop shortcut with the cairn icon. `scripts/update_and_run.bat` runs it |

## Tests and builds

| Command | What it checks |
| --- | --- |
| `cargo test --release -p terrane_core` | World core. Must pass. |
| `cargo test --release -p orvale_core` | Game code, settings file, version, hub, palette, placement. |
| `cargo test --release -p terrane_app` | Renderer and menus, including headless menu tests and the naga shader parse. |
| `cargo build --release -p orvale_game -p orvale_launcher --locked` | Builds the game exe (`terrane_app.exe`) and the launcher. This is CI's command. `-p terrane_app` alone builds only the library. |
| `cargo test --release -p terrane_core --test boundaries` | The engine boundary guard (also part of the test above). Lists the engine files that name the game |
| `cargo tree -p terrane_app -i wgpu` | Must show wgpu 30.0.2 only. `Cargo.lock` can list other versions as well. |
| `cargo fmt --all -- --check` | Formatting. Clean on `main`. |
| `cargo clippy --release -p terrane_core --all-targets` | Lints for the core. Two warnings in `anim.rs` on 4 Dec 2026. Keep it from growing. |

## Idea sources

- **Continuity** (github.com/PepperCode1/Continuity, LGPL-3.0). The idea of a grainy, distance-faded edge between connected textures came from it. No code or assets were copied. The shader in `terrane_app` is our own.
