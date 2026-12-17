# 2026-12-15 Character select screen (PR 2 of the races work)

## Made
- Generic scene seam in `terrane_app::game`: `Scene`, `SceneFigure`, `Game::scene()` and `Game::world_chosen(world)`. While a scene is on, the window uses its camera, draws its figures (no player body) and streams a small view round the eye.
- `orvale_core::character_pose` (idle pose per race, held item) and `character_stage` (carousel and camera as pure numbers: neighbours smaller and greyed, flight rotunda to founding chamber, push-in).
- `orvale_game::characters`: select state, egui over the scene (header, bevelled stats panel with skill glyphs and buff colours, arrows, Back/Play/New, name field, Create). Hooked into `Builtin` (`scene`, `menu_open`, `tick`, `frame`, `world_chosen`, `capture_menu`).
- Capture presets: `hall_rotunda+characters_pick`, `_pick_2`, `_new`, `_new_2` (shots in /mnt/project-files/character-select/).

## Verified
- Boundary guard and character_stage/pose tests pass; headless lavapipe captures show both views.

## Not verified
- Nothing on a real GPU. The flight itself and the Play push-in were not captured as frames. Nothing calls `world_chosen` yet (the saved-worlds thread fires it). Characters are not saved yet (the list starts empty in play).

## Next
- /admin structure character_select; warm hall lighting; per-character files after the world-list PR merges; detail pass on the hall.

## Update 16 Dec: character files, loops, lighter hall
- `orvale_core::save::characters`: `saves/characters/char_<id>/character.txt` (plain-text card: id, name, race, Hearth level, xp, skill levels, created, played) and `profile.sav` (profile in the save codec, seed 0). Select reads the list, Play loads the character's profile into the world, Create makes a fresh profile with the race kit. `Game::profile_saved` writes the active character on every player save (only when it changed).
- Both carousels loop (unbounded target, shortest-way wrap). Hall: floor slab 8 layers to 2 (226k to about 128k blocks); build stays about 35 ms.
- Not verified: real GPU, the Back/Play buttons in glass mode on his build.

## Update 16 Dec 01:00: flight hitches
- PC round 2: 250-330 ms CPU frames during the hall-to-chamber flight. Suspect: `sync_stream_centre` re-sent `Cmd::Camera` as the flying eye crossed chunk borders. `Scene.anchor` now fixes the stream centre at the hall's middle for the whole scene. Not measured (needs the PC). If hitches stay, run with TERRANE_FRAME_LOG and read the lap marks.
- TERRANE_SAVES_DIR now also turns saving on in headless/scripted runs.

## Update 16 Dec 01:50: the hall alone, with its own light
- While a scene is up the world thread streams only the authored zones (`Generator.only_zones`, `Cmd::ZonesOnly`, sent from `sync_world_view`): everything else reads as air, so no terrain, trees, sea or far rings show. The zone box is 9 x 10 x 9 chunks (the hall is 4 x 3 x 4, the rest is air margin). Zones grow no ground plants or seabed props; wall/lantern props are still found.
- `Scene.light` (`SceneLight`): fixed night sky, soft moon ambient, lanterns at full glow, no weather, whatever the world clock says. Zone chunks always bake block light (warm glow), `TERRANE_BLOCK_LIGHT` not needed.
- Proof captures: `hall_rotunda+characters_outside` (looking away: empty night) and `_outside_back` (the hall alone on its slab). Not seen on a real GPU.

## Update: /admin structure character_select (16 Dec)
- Made: `orvale_core/src/structure.rs` (text file format by block name: header, origin, size, `p` palette lines, run-length `row y z` lines; encode/decode), `character_hall::lazy_zone(root)` loads `<saves>/structures/character_select.txt` over the built-in hall, `Action::Structure` (`/admin structure character_select [visit|save|reset]`, needs cheats), `Cmd::SaveStructure`/`Msg::Structure` in the worker, `terrane_core::world` no longer loads or saves edits inside a zone, so hall edits never reach a world file.
- Verified: unit tests (round trip of the real hall, override replaces built-in, bad files refused), scripted run `docs/workflow/input-scripts/admin_structure.input` on lavapipe (command parsed, landed in the hall at -24951/11/-24927, wrote a 171 KB file), relaunch log "character hall: 128413 blocks from ... (0 unknown names)".
- Not verified: editing by hand with the block tools and loading the edited file on a real GPU; the file loads from the next launch, not live; non-block data (signs, banner designs, container contents) is not saved.
- Next: hot reload without a restart; the hall detail pass; more lighting options.

## Update: laps for the hall-opening stall (16 Dec)
- PC round 4: nothing over 50 ms in the flight or carousel; the `menu` span is 400 ms (once 1.9 s) on the frame that opens the hall. `Select::open` only reads small card files, so the suspect is `open_world`'s `finish_switch` (synchronous old-world save and retire) running in the same menu step. `open_world` now logs `open_world: switch X ms, world_chosen Y ms` beside the existing `switch:` marks. Next: read the PC log; if the switch dominates, move the old-world save off the menu frame.

## Update: the hall saves its sign text, banner paintings and chest contents (16 Dec)
- Nate (16 Dec 04:28 UTC): save orientation, all data and lantern lighting too. Orientation and block state are separate block ids, so they were already saved by name; lantern light is baked from the blocks. The block data outside ids (sign text, banner designs, container contents) is now saved by `/admin structure character_select save` as `<name>.signs.dat`, `.banners.dat`, `.containers.dat` beside the hall file (same formats as a world's, world cells), and `App::merge_structures` puts them over every world's own inside the hall box at world load (and clears the world's own there).
- Verified: unit test of save plus merge; build. Not run in game: placing a sign or chest in the hall and seeing it after a relaunch. Not saved: door open state, bed colour data held outside ids, anything stored per world elsewhere.

## Update: one export file, clearer commands, clickable path (16 Dec)
- Nate (16 Dec 04:39 UTC): save to one file he can send back, intuitive commands, path in chat coloured and clickable.
- Made: `/admin structure character_select [visit|export|folder|reset]` (old `save` is now `export`, one file `<saves>/exports/character_select.orvale-structure.txt` with the blocks and `section signs|banners|containers` blocks, replacing the sibling files), `folder` shows it in Explorer/Finder, the export line in chat is aqua, underlined, and a click while the chat box is open reveals the file (`Line.link`, `Log::push_link`, `chat::show` returns the clicked link). Tests: round trip, sections merge into a world.
- Not verified: the click itself and Explorer/Finder opening (needs a real window); on Windows the path is shown without the `\\?\` prefix.
- Next: when Nate sends the file back, embed it as the built-in hall (not done: the loader reads only the saves folder).

## Update: world-open stalls (16 Dec)
- PC marks (hall open = world switch): `map reset` step 13-1400 ms was `map::start` reading the saved map tiles on the menu frame; `load_player` ~250 ms was `add_village_banners` building a second full WorldPlan (twice per load).
- Made: map tiles load on the map thread (store starts empty, filled by the thread); `add_village_banners` reuses `self.terrain.plan` when the seed matches. Look-neutral.
- Verified: build, map tests, scripted admin run still passes. Not measured: needs the PC marks again (`switch: map reset`, `switch: load_player`).
## Update: export line kept short (16 Dec)
- PC check of #1494: export, `folder` and the click work, but with the chat open the long wrapped path ran under the input box and could not be clicked. The line is now short (file name only, full path is the link).

## Update: hall moved to y -416, camera markers (16 Dec)
- #1496 widened the build range to -512..511. The hall's zone box now starts at chunk y -13 (blocks -416..-96, floor at -408), far under the natural floor. `structure::decode` and `read_extras` place a file at the zone's corner from its own `origin`, so an export made at the old height (y 0) still loads in place (test `a_saved_hall_file_replaces_the_built_in_one` uses an old-origin file).
- While the player stands in the hall box (only `/admin structure` takes them there), gold motes mark the carousel camera rest position and aqua motes the creation view's, as particle columns (`character_stage::camera_marks`).
- Verified: tests, scripted run (hall renders and exports at y -405), marker motes seen faintly in a lavapipe shot, then enlarged. Not checked on a GPU.

## Update: PC round 6 follow-ups (16 Dec)
- Switch marks fell to 29-79 ms; ~200 ms stayed in the menu span: `open_world` built the world plan itself, before the switch marks. `worker::plan_for` now caches the last 4 plans (one build per seed, waiters share it) and `prefetch_plans` builds the 3 most recent worlds' plans on a background thread when a menu opens.
- Export line is one short row (it wrapped under the input box); carousel marker is lime (gold hid in the trim), bigger motes.
- Not mine: chat rows drawn over by a toast (level-up and item toasts share the chat area); passed to the coordinator.

## Update: hall under the spawn, spawn kept ready (16 Dec)
- Nate (16 Dec 06:07 UTC): hall centred at x 0, y -400, z 0; spawn and the player's spawn stay loaded during the select; the hall loads lightly.
- Made: `ORIGIN` is now [-73, -416, -64] (middle of the two rooms at x 0, z 0; floor y -408), zone box MIN [-4,-14,-3] DIMS [7,5,6] (hall plus one air chunk round it, 210 chunks, down from 810). Export files carry an `anchor` line; loading moves the file by how far the anchor moved, so old exports (hall at -24992/0, then -416) load in place (`decode`/`read_extras` take the anchor). The select no longer switches the world to zones-only: the hall is alone by depth. `Cmd::Preload` keeps the finest ring round the player's own position loaded during a scene (`lod::select(p, MIN_RADIUS, 1)` added to the selection). The scene's stream anchor is the hall's mid-height (y -368) so the two-chunk vertical ring covers the whole hall. `TERRANE_PRELOAD=0` turns the preload off for A/B. All world-switch plan builds go through the cached `worker::plan_for`.
- Verified: tests, hall capture at the new spot, scripted export (origin/anchor written). Not verified: that the spawn ring is actually built during a real select (the script runs skip the select; needs the PC with TERRANE_CHUNK_LOG), and the first open of a brand-new world (~0.9 s, plan is not prefetched for a world that does not exist yet).

## Update: hall lighting under a loaded spawn (16 Dec)
- Made: PC round 8 saw the hall dark blue with the preload on and golden with it off. Cause: the shadow box is 700 blocks deep, so the spawn terrain 400 blocks above the hall shaded it once it was built. While a scene with its own light is up, only chunks with origin y at most 128 above the camera cast (`Gpu.shadow_near_only`, set in frame.rs, used in render/draw.rs).
- Verified: release build, shadow unit tests. Headless capture of the pick preset does not load the spawn, so it cannot show the difference.
- Not verified: the golden hall with preload on, on a real GPU (PC check needed).
- Next: PC check of the lighting with the preload on; the "NOT filled after 5 s" check in the OFF switch log may run before chunks are requested.

## Update: never spawn in the hall (16 Dec)
- Made: Nate spawned inside the hall after Play. An admin visit left the hall position in the player save, and the save's pose is restored on load. `apply_snapshot` now drops a pose whose eye is inside `character_hall::bounds()` (the player spawns on the plaza as a new one does), and `player_snapshot` saves no pose while the player is in the hall (`in_hall` in app/mod.rs).
- Verified: release build, snapshot tests. Not run in a real world: I did not reproduce the stale save.
- Not verified: no other path (falling in, other save kinds) puts the player in the hall; respawn uses the plaza.

## Update: Nate's hall built in, `.orv` extension (16 Dec)
- Made: Nate's exported hall is now the built-in one (`crates/orvale_core/assets/character_select.orv`, `include_str!` in `character_hall.rs`); a file in the saves folder still wins. Exports are named `<name>.orv`; old `.orvale-structure.txt` files are still read (`structure::find`, `legacy_path`) and Reset deletes both. Sublime syntax in `tools/editors/orv.sublime-syntax`. His file had empty signs/banners/containers sections, so nothing extra to merge.
- Verified: structure and hall tests (the repo file decodes with no unknown names), boundary guard, release build, headless capture of the pick view renders it.
- Not verified: the syntax file in Sublime Text itself; a real GPU look. The built-in hall's sections are not read when the saves folder has no file (only the blocks are built in).
- Next: embed the file's extras if a later export has signs, banners or chests.
## Update: nameplates and side clicks (16 Dec)
- Made: nameplates over the chosen character and its two neighbours (name; the race's skill glyph, race and level; neighbours smaller and dimmer), placed by projecting each figure's head through the scene camera with the player's FOV setting (`Select::ui(.., fov_deg)`, `nameplates` in `orvale_game/src/characters.rs`). A plate that would fall under the stats panel slides left of it. Clicking the left or right 28% of the screen turns the carousel (and the race ring in the creation view); the panel, arrows and buttons keep their own clicks (`side_zones`, zones registered first). Hover shows an edge glow and a pointing hand.
- Verified: release build, characters tests, headless captures plates_characters_pick(_2).png.
- Not verified: a real click on the side zones (scripted Play skips the select, so no input script reaches it), real FPS/GPU look, a non-default FOV setting, the plate height on the creation-view ring (plates are off there).

## Update: eight points round the fire, the chosen one lit (16 Dec)
- Made: the carousel ring spaces characters evenly (58 degrees, closing to 45 with eight) at one radius round the fire, so up to eight stand on eight equal points; the hall holds at most eight (`character_stage::MAX_CARDS`; `Select::open` takes the first eight, New is greyed when full, `create` refuses). The ring now shows every card, not just three. The chosen figure is warmed towards firelight and stands in a soft warm pool on the floor (egui overlay, projected from its feet). Preset `characters_eight`.
- Verified: stage tests including a new one (eight points, equal radius, 45 degrees apart), release build, headless captures ring_characters_eight.png and ring_characters_pick_2.png.
- Not verified: a real GPU; the pool is an overlay on the picture, not a light in the world (the renderer has no per-figure light). Characters behind the fire are seen across it.

## Update: starting gear as a row of slots (16 Dec)
- Made: the creation view's "Starts with" line is now one horizontal row of real slots (`paint_slot`, up to 46 px, shrinking to fit): the gear in order, then the pouch with its counts. Hovering a slot shows that item's own tooltip (`show_tip` with the new character's profile). The panel takes clicks over it (`char_panel_absorb`, registered before the slots). `kit_stacks` in `orvale_game/src/characters.rs`.
- Verified: release build, characters tests, headless capture kit_characters_new_2.png (Elder: six slots).
- Not verified: the hover tooltip itself (a capture has no pointer), a real GPU. The kits still hold stone tools; Nate's example named a wooden sword plus the skill's tool and 16 bread and seeds, which is a data change not made.

## Update: E types in the name field (16 Dec)
- Made: `pack_key_press` (app/input.rs) hid the Pack and Hearthbook key presses from egui so their letter does not land in the creative search; with the character name field focused that swallowed E (the Hub bind). It now lets any press through to egui while a menu is open and a text field wants the keyboard (`egui_wants_keyboard_input`), so every letter types, whatever it is bound to. The Pack close-with-empty-search rule is untouched (menu_open is false there).
- Verified: release build, key tests. Not verified: typing in the real window (no input script reaches the select).
- Checked other binds: the rest of `on_key` already ignores play binds while a menu is open; only the unguarded ones are F-keys.

## Update: the opening E never types, repeats and IME text included (16 Dec)
- Made: Nate reported E landing in the creative search when E opens the inventory. The press itself was already hidden from egui (`pack_key_press`), and #1521's menu-field change only applies while a menu or the character select is open, so I could not find a path that types it from a plain tap by reading the code. The remaining leaks are the key's auto-repeat (a slightly held E) and text an input method commits (`Ime::Commit`), neither of which was hidden. Now `hide_key_from_egui` (app/input.rs) remembers a hidden Pack/Hearthbook press (`Input.hidden_press`), hides its repeats until release, and `hide_ime_from_egui` drops an IME commit within 0.6 s of it. Keys pressed after the window is open still type.
- Verified: release build. Not verified: the real key path (scripted input skips egui; xdotool against a hidden window was not tried), so this is a fix for the two leaks I found, not a reproduction.
- Next: if E still types, get the exact steps (tap or hold, which keyboard layout or IME) from Nate.

## Update: Create goes back to the rotunda, not into the game (16 Dec)
- Made: `Select::create` now saves the character, adds its card, selects it and flies the camera back to the rotunda (`go_pick`), clearing the name field. It no longer pushes in or leaves the screen: Play enters the game, reading the new character's file.
- Verified: release build, characters tests. Not verified: the flight itself in a run (no input script reaches the select), a real GPU.

## 17 Dec: wooden kits, chains, east wall, lanterns
- Made: every race starts with a wood sword + its tool (pickaxe, axe, bow, hoe, rod) + 16 wheat bread + 16 wheat seeds (Nate: yes). In `assets/character_select.orv`: all 1,447 `iron_bars_block` became `chain` (p 26), the missing east wall of the founding chamber (x 178-181, z 92-100, y 40-49) filled from the ring above it, and 32 floor lanterns on one-block deepslate-brick posts added where the light flood left floor cells under level 6 (dark floor 94% -> 6%). New test `the_hall_hangs_chains_not_bars_and_has_its_east_wall`.
- Verified: orvale_core lib tests (character_hall, race), release build, captures of the rotunda and chamber on lavapipe.
- Not verified: real GPU look; whether the chain curtains in the windows read as bars; Warden's bow has no arrows in the kit.
- Next: Nate's eye on the lantern spacing; arrows for the Warden if wanted.

## 17 Dec: neighbour click areas and turn direction
- Made: each neighbour's nameplate, figure and 26 px of clearance is a click area (cut back at the chosen character's area, the stats panel and the buttons) that brings that character to the front, with a soft accent highlight and a pointing hand. `Select::turn(screen_dir)` now maps left/right to the carousel step from where the figures stand, and the arrows, keys and side zones all use it.
- Found: the old left/right steps went the wrong way (left click brought the card from the right). Test `a_turn_to_the_right_brings_the_figure_on_the_right_to_the_front` fails on the old code for 3 to 8 cards and passes now.
- Not verified: the click areas under a real pointer (scripts skip egui), the look of the highlight.

## 17 Dec: stat rows
- Made: in the character panel each stat row is now glyph, name, dotted leader, value. The dots sit on one 6 px grid for the whole panel so they line up from row to row.
- Verified: release build and a lavapipe capture. Not seen on a real GPU.
