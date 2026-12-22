# Scripted input (headless key, mouse and check runs)

Read this when a bug depends on a key, a click, a hover, a drag, a scroll or a count, and a picture alone
will not show it. A capture (`TERRANE_CAPTURE`) draws fixed poses and sends no input, so it cannot press a
key. Scripted input (`TERRANE_INPUT`) replays timed input inside the app and checks the state it reaches.

## What it does, and what it never does

- The window is hidden and inactive, as in capture mode. The cursor is never moved, grabbed or hidden, and no
  OS keystroke or click is sent. Every step goes to the app's own handlers (the same ones the window's events
  call), so a run cannot reach the desktop it runs on.
- Shots and the report go to a folder, `captures/input` by default, or `TERRANE_INPUT_OUT`.
- A script that uses `/gamemode` needs `cheats = true` in the settings file. On Linux that file is `$XDG_CONFIG_HOME/orvale/settings.txt`, so point `XDG_CONFIG_HOME` at a temp folder with that line rather than editing your own settings.
- No save is read or written (a run saves into its own temp folder, `seed::saves_dir`, never `saves/`), and a run never writes the player's `settings.txt`, even when a step rebinds a key
  (7 Dec: a rebind check saved an unbound Walk forward into a real settings file). A run starts a sample player on seed 7, like a capture.
- It does not run with `TERRANE_CAPTURE` at the same time: the app exits with status 2 if both are set.

## Run it

Linux needs these packages before `cargo build` (Debian or Ubuntu): `libasound2-dev libudev-dev libxkbcommon-dev
libxkbcommon-x11-0 libwayland-dev pkg-config mesa-vulkan-drivers xvfb`. Without ALSA the build fails in `alsa-sys`.

Linux (CI and cloud containers), under a virtual display:

```sh
cargo build --release -p orvale_game --locked
TERRANE_INPUT=docs/workflow/input-scripts/pack_move_item_count.input \
TERRANE_INPUT_OUT=/tmp/inp/pack \
xvfb-run -a -s "-screen 0 1280x800x24" target/release/terrane_app 7
cat /tmp/inp/pack/report.txt
```

Windows PC, in a worktree (never `C:\dev\Orvale`, which stays on `main` for the capture station), one run at a time:

```powershell
$env:TERRANE_INPUT = 'docs\workflow\input-scripts\pack_move_item_count.input'
$env:TERRANE_INPUT_OUT = 'captures\input'
.\target\release\terrane_app.exe 7
Get-Content captures\input\report.txt
```

Mac: the same `TERRANE_INPUT=... target/release/terrane_app 7` line in a shell.

The exit status is 0 when every check passes and 1 when one fails. The report has one line per check and per
shot:

```
PASS expect pack open (got open)
shot pack_before -> captures/input/pack_before.png
log after_move: state pack open chat closed menu closed selected 0
```

## The script language

One command per line. `#` starts a comment. Lines run in order. Only the waits take time.

| Line | What it does |
| --- | --- |
| `wait <frames>` | Does nothing for N frames. Frames are the app's draw frames, so the wait is as long as the machine makes it. |
| `wait_ms <ms>` | Does nothing for this long on the wall clock. Use it at start-up to let the world load. |
| `key down\|up\|tap <Key>` | A key pressed, released, or pressed and released on the next frame. Key names are winit's `KeyCode` names: `KeyA`, `Digit1`, `Escape`, `Tab`, `ShiftLeft`, `ControlLeft`, `ArrowUp`, `F5`. `ShiftLeft` or `ShiftRight` held also sets Shift for the UI, so a click with it held is a shift-click. |
| `mouse middle <x> <y>` | The pointer this many pixels from the middle of the window, for a map or anything else drawn around it, at any window size. |
| `wait_for <ms> <check>` | Waits until a check holds, written as after `expect`: `wait_for 15000 sign open`. Fails after that time (and 60 frames). Use it after anything the world thread answers, instead of a fixed wait and an `expect`. |
| `tap <control>` / `hover <control>` | Waits until the control with this name is drawn and still, then presses it (or only points at it). Fails after 15 s (and 60 frames) without it. Prefer this over pixels: it works at any window size (`TERRANE_CAPTURE_SIZE=1920x1080`) and after a layout change. Names: a button's label (`play`, `back-to-title`), or a group, a slash and a name. The groups are `tab` (sound), `hud` (conjure), `face` (book), `bag` (0), `hot` (1), `offer` (0) and each option row's own name (`frame-cap`, `weather`). Give a new control a name with `targets::note`. |
| `talk <role>` | Stands by the nearest villager of this trade or name and speaks to them. |
| `film <name> <frames> <gap ms>` | Shots `<name>_00`, `_01` and so on, kept in memory and saved at the end, so a move between menus can be seen. The report has each frame's time. |
| `mouse move <x> <y>` | The pointer at window pixels x, y. The menus and hover see it through egui. |
| `mouse down\|up left\|right\|middle` | A button pressed or released where the pointer is. |
| `click left\|right\|middle [x y]` | Moves to x y if given, presses, releases on the next frame. |
| `drag <x0> <y0> <x1> <y1> <n>` | Left button from x0,y0 to x1,y1 over n frames, then released. |
| `stand <x> <y> <z> <yaw> <pitch>` | Puts the feet and the view at a place (yaw = atan2(dz, dx), radians; pitch up positive) and zeroes the velocity. For placing and breaking at an exact aim. |
| `hold` | Turns on flight for the rest of the run: no gravity and no collision, so a `stand` view stays where it was put. Use it before any capture that must hold a fixed pose (for example the farm lab's `farm_lab_wet_rows` overhead). |
| `nobody` | Keeps the player's own figure out of the frame for the rest of the run, so an overhead view shows only the world. |
| `scroll <lines>` | Wheel up (positive) or down (negative). It steps the hotbar in play. |
| `look <dx> <dy>` | Raw mouse motion, as for turning the view. It turns the view only while the pointer is captured. |
| `chat open\|close` | The chat box, as T and Escape. |
| `chat type <text>` | Types the text into the open box, spaces and slashes kept. Fails the run if the box is closed. |
| `chat send` | Sends the open box's line, as Enter does (the box closes). |
| `sign type <text>` | Types the text into the open sign box's live line (spaces kept). Fails the run if the box is closed. A sign opens its box when it is placed or right-clicked. |
| `sign enter\|back\|esc` | Enter (next line, or done on the last), Backspace, or Esc (keeps the writing and closes the box). |
| `expect sign open\|closed` | The sign box is open or closed. |
| `expect sign_line <i> <text>` | Line `i` (0 to 3) of the sign being written, or of the sign aimed at, says exactly this. |
| `give <item> <n>` | Puts n of a material in the bag, as a pickup would. Setup for a count check. Item names are the material table's keys, such as `orvale:oak_log`. |
| `shot <name>` | A PNG named `<name>.png`, taken on this frame. The script waits until it is saved. |
| `log [label]` | A line of state in the report: whether the Pack, chat and menu are open, the selected hotbar slot, whether the mouse is captured and the held block. |
| `expect count <item> <n>` | The bag holds exactly n of the item. |
| `expect count_min <item> <n>` | The bag holds at least n of the item (for results that depend on game time, like smelting). |
| `expect pack\|chat\|menu\|map\|trade\|wheel open\|closed` | The state of that panel (`map` is the fullscreen world map). |
| `expect kills <creature> <n>` | At least n kills of that creature (`zombie`, `sheep`) are on record in the Bestiary. |
| `expect bag charms\|companions <n>` | `charms` is the Talismans bag; `companions` is the pen. Holds exactly n pieces, no book page open. |
| `expect pouch <n>` | The pouch on the open Hearthbook page (Talismans bag or Companions pen) holds exactly n pieces. |
| `expect side <item\|none>` | The companion at your side (picked in the Companions pen) is `<item>`. |
| `expect selected <slot>` | The hotbar slot picked, 0 to 8. |
| `expect creative tab <n>` | The creative window's category tab, 0 is All, then the categories in order. |
| `expect creative search [text]` | The creative window's search text (one word; leave it out for an empty search). |
| `menu key <enter\|up\|down>` | Presses that key in the focused menu field (scripted keys skip egui, so Enter in a search bar needs this). |
| `menu type <text>` | Types into the focused menu field (egui text), such as the creative search. Use `chat type` for the chat box. |
| `expect debug fps\|compact\|full` | The debug plate's preset (F3 steps through them). |
| `expect held <item>` | The bag key of the stack in the selected hotbar slot, or `none`. |
| `expect aimed <name>` | The block the aim meets, by its block name (`gold_leaf`, `cobble`), or `none`. |
| `expect aimed_not <name>` | The aim meets a block, and it is not this one (a cut crop's soil can read wet, tilled or plain dirt). |
| `expect line <phase>` | The cast line is `flying`, `floating`, `nibble`, `bite`, `done`, or `none`. |
| `expect have <item> <n>` | Exactly n of the item across bag and sacks. |
| `expect blow <share>` | The share of the last hostile blow that got through the guard (1 whole, 0 turned aside). |
| `expect parried <min> <max>` | Blows turned aside whole so far. `stunned` and `wounded` count creatures the same way. |
| `expect gear <slot> <item>` | The armour slot `helmet`, `chestplate` (or `chest`), `leggings` or `boots` holds the item key, such as `orvale:wood_helmet`. `none` means the slot is empty. |
| `expect pos <x> <y> <z> [tol]` | The player's feet are within `tol` blocks (default 0.5) of x, y, z on every axis. |
| `expect bind <name> <text>` | The bind text in the settings for an action, by its file name (`forward`, `pack`, `hotbar_3`). Text is `Ctrl+KeyP`, `MouseLeft` or `none`. |
| `mark` | Remembers where the feet are now, for `expect moved`. |
| `expect moved <blocks>` | The feet moved at least this far across the ground (x and z) since the last `mark`. Use it when a walk may be stopped by a wall, and read the report's `moved` figure. |
| `wait_settled <ms>` | Waits until the world thread has caught up (it is asked directly, after at least 700 ms) and no chunk is still revealing. The report says how long it took (PASS) or why it did not (FAIL: what is still hidden or queued). Use it after `/tp` or a flight to time streaming. |
| `wield <item>` | Puts one of the item in the selected hotbar slot, replacing what was there (setup for an ability or a held-item check). Item names are bag keys such as `orvale:rime_sword`. |
| `expect weather <word>` | The weather being held is this `/weather` word, or `natural` while the climate decides. |
| `expect time <name>` | The time choice nearest the clock, such as `Night` (the pause menu's names). |
| `expect breath <min> <max>` | The breath left, in seconds, is between min and max (inclusive). |
| `wait_vitals <min> <max> <health> <ms>` | Waits until the breath left is in min to max and health is at most `health`, or fails at the timeout. |
| `wait_line <phase> <ms>` | Waits until the cast line is in this state, or fails at the timeout. |
| `wait_blow <ms>` | Waits until another hostile blow or arrow reaches the player. |
| `wait_game <ms>` | Waits this much of the game's own time, which runs slow on a slow machine. |
| `expect mana <min> <max>` | The mana left is between min and max (inclusive). |
| `expect holes <max>` | At most `max` chunks were dropped so far while the ground they covered was still wanted and nothing else drew it (a hole opened by an unload). Should stay 0. A teleport's deliberate clear is not counted. |
| `tick skip <n>` | Jumps the growth clock (crops, bushes, orchard fruit) ahead n game ticks, 20 a second. |
| `quit` | Ends the run here. |

A `stand` far from spawn (a lab) needs `wait_settled` before a `shot`: aim checks pass at once because the world thread has the blocks, but the picture is bare sky until the chunks stream in.

Two shortcuts expand at parse time: `key tap` and `click` are a press and a release on the next frame, so a
game that needs a frame between them sees one. `drag` is a press, one move per frame, and a release.

## The example scripts

All four live in `docs/workflow/input-scripts/`. Each one reproduces a case the threads could not reach
before, and each checks what it can:

| Script | Case | What it checks |
| --- | --- | --- |
| `title_hover_updates.input` | Hover on a title button, then move away and back | Two shots a fixed time apart, and a re-entry shot, to compare by eye (the shine must not restart). Checks the menu is open. |
| `furnace_menu.input` | Places a furnace at the spawn, opens it, shift-clicks cobble and coal in | The furnace is aimed and its menu opens. By eye: gray flame and arrow at rest, a lit flame and a filling gold arrow while it smelts. |
| `menu_transitions.input` | Films the moves between the title, options, updates and pause | The menus open and close. By eye, on a real GPU: each strip moves smoothly, with the gold border on its glass. |
| `pack_transitions.input` | Films the Pack opening, its turn to the Hearthbook and back, the mode switcher and the portal wheel | The Pack, Hearthbook and wheel open. By eye, as above, and the bag and hotbar stay put. |
| `trade_menu.input` | Talks to the grower, asks for their wares, picks an offer | The grower is found. By eye: every offer in whole rows, then the detail panel beside the Pack. |
| `title_menus.input` | Options, three tabs clicked in quick succession, a frame cap, a switch, Back, Updates folded, Esc | The menu stays open. Compare by eye: the tab plate and the choice mark sit on the last pick, and the newest update folds. |
| `pack_move_item_count.input` | Inventory dupe: move a stack with two clicks | The count stays at 5 after the move. The duplicate bug changes it. Shots before and after. |
| `chat_close_then_m.input` | Chat closes, then M | After the chat closes, M opens the Pack (on its book) and the expect passes. Shot to see the Pack is not greyed. |
| `creative_first_open.input` | Creative window on first open (E): the All tab shows its items without a tab click | The window reports 142 items and the shot shows them. Before the fix the grid was blank. Needs `cheats = true`. |
| `creative_menu.input` | Creative window: a click takes a stack, a drag from the grid drops one on an empty hotbar slot, and the Pack tab opens the gear face | Two stacks of 64 autumn leaf in the bag after the click and the drag. Needs `cheats = true` for `/gamemode`. |
| `chat_commands.input` | Chat commands: /help, /home, /sethome, /give, /speed, /clear (now empties the bag) | The bag holds 16 oak logs after `/give`. Shots of the help list, the errors and the cleared log. Needs `cheats = true` in the settings file (`XDG_CONFIG_HOME` pointed at a folder with `settings.txt`). |
| `chat_enchant.input` | /enchant: suggestions with each enchant's max, Keenedge XL past the peak, Bulwark off its fit on a sword | Shots of the list and the sword tooltip with both badges. Needs `cheats = true`. |
| `sprint_while_empty.input` | Sprint with an empty stamina bar | Holds Shift and W for about two seconds with shots. The stamina bar is checked by eye, because the game does not expose stamina to `expect` yet. |
| `workbench_grid_craft.input` | Workbench grid: fill from a recommendation, craft once, shift-craft the bag, right-click to clear | Eight checks on the bag's counts after each craft. Holding `key down ShiftLeft` makes the next click a shift-click. |
| `chat_suggest_scroll.input` | Chat suggestions: `/give ` list scrolls with the wheel, the hotbar does not move, a later-argument row shows the whole command | Three checks (box open, hotbar still slot 0, box open again). Shots of the first-argument list, the scrolled list and the third-argument rows. |
| `creative_tabs_all.input` | Every creative category tab clicked in turn, each checked for the switch | Eight checks on the tab index. Lost clicks in headless runs were the bug. |
| `open_world_load.input` | Load timing for opening a world from the list: read `load open`, then `near_in` and `all_done`, which count from that click | Needs `TERRANE_PLAY_WORLDS=1`, `TERRANE_LOAD_LOG=1` and an empty `TERRANE_SAVES_DIR`. Opens the seed's own world. |
| `options_search.input` | Options search: type, results list, Enter jumps to the row, Esc clears before leaving | Shots only (no expects on the list yet); coordinates for 1280x720. |
| `recipe_viewer.input` | Hearthbook recipe viewer: search box takes typing (E and a digit do nothing), open an item, Made/Used/Raw tabs, star, follow an ingredient, Back up the trail, hand a recipe to the Workbench | Six checks (pack open, selected slot 0, pack open after Back). Shots rv_*. Clicks are `mouse move`, `wait 3`, `mouse down left`, `mouse up left` (see the click lesson below). |
| `recipe_links.input` | Recipe links: right-click a recipe in the Pack's Recipe Book opens its Hearthbook page; the card's "Fill Pack grid" fills the Pack grid; the output crafts it | Four checks (pack open, bars 5, coal 5, iron ingot 1). Shots rl_*. Coordinates for 1280x720. |
| `options_search_recipe.input` | Pause > Options search finds a recipe; Enter closes the menus and opens the book on that item | Three checks (pack open, book open, pack open after Back). Opens the Pack once so recipes unlock. |
| `creative_search_focus.input` | Creative search takes typing on open; Escape and the empty-search Pack key still close | Four checks on the search text and the window state. |
| `debug_plate_presets.input` | F3 steps the debug plate: FPS only, compact, full, back; F3 is ignored with a menu open | Seven checks on the preset and the menu. Shots of each preset. |
| `sweep_fell.input` | Sweep: an iron axe fells a stacked log column from the top, logs coming down one by one | One expect on the bag after the chop (4 or more logs back). Shots of each beat. Written untested. |
| `keybinds_rebind_check.input` | Rebind a key to a combo, a clash, a reset and an unbind; then check the defaults still answer | Eleven checks on the bind text and the game state. Shots of the Controls tab. |
| `sword_abilities.input` | Sword abilities: Wildstep dashes, Arclight Cleave casts, Frostfall is refused for low mana | Five checks: moved at least 4 blocks, then mana after each cast in its band (Survival, mana starts full). Shots abil_*. |
| `talisman_pouch.input` | Talismans pouch: shift-click a talisman in from the hotbar, drag one in, shift-click one out | Eight checks on the pouch count and the hotbar cells. Shots of the flight, the carry over the pouch and the sorted landing. |
| `breath_drown.input` | Breath: Creative does not drown; Survival under the sea runs out, takes damage, and refills on land | Breath and health at each step. Needs `cheats = true`. |
| `garden_drops.input` | Garden drops: blocks that are no resource give nothing and stay, resources drop and grow back, a placed plank breaks as usual | 46 checks on the aimed block and the bag. Needs `cheats = true`. |
| `channel_outline.input` | The irrigation channel's aimed outline on each shape in the garden lab (`TERRANE_GARDEN_LAB=1`) | 4 checks on the aimed block, 6 shots to look at. |
| `quick_equip.input` | Right-click equip: talisman into the bag, swap within a family, refusal of a lower rank, a companion to your side | Eight checks on the bag counts and the hand. Shots of each toast. |

The coordinates in the scripts are window pixels at the default 1280x720. They were read from the screenshots
of a run on Linux, so they hold for that size. For another `TERRANE_CAPTURE_SIZE`-style size, or after a
layout change, run the script once, open the shot, and move the coordinates.

## Adding a case

1. Start the game and take a shot of the state before the step, with `shot`.
2. Write the steps. Put a `wait` or `wait_ms` after any step that needs the app to react.
   Time a walk or any motion with `wait_ms`, never `wait`: a frame count moves a different distance on each machine.
   `expect moved <blocks>` needs a `wait_ms` walk (move_after_menus, 8 Dec: 90 frames gave 0.31-0.37 blocks on the PC).
3. Add `expect` lines for every state that can be checked. A check the game exposes (`pack`, `chat`, `menu`,
   `selected`, `count`) is better than a look at a picture.
4. Run it, read `report.txt`, and look at the PNGs. A FAIL is either the bug or a wrong coordinate. The
   shot before the failing step tells which.
5. Put the script in `docs/workflow/input-scripts/` and name the case in its first comment.

## Limits

- **Launcher not covered.** The launcher (`orvale_launcher`) is its own app and does not run this loop. The
  title screen of the game is covered, including its UPDATES button. A launcher harness is a follow-up.
- **Typing is by text, not keys.** `chat type` puts text in the box directly. Keys pressed while the chat is open
  still go to the box through the key path, but the scripts do not press them.
- **Stamina and other numbers are not exposed to `expect`.** Add one by reading the state in `app/script.rs`
  (`script_check`), not by reading pixels.
- **Timing is not a check.** Shots and waits are frame-based or wall-clock-based, so a frame-rate change moves
  them. Compare runs on the same machine.
- **GPU-only bugs still need the PC.** A headless run uses a software renderer, so a render bug can pass here
  and fail on the PC. A run here shows the logic; the PC run shows the look.
- **Pointer over the 3D world.** Clicks reach the world's `on_click` and `on_place` as a real click does, but
  the aim comes from the camera, so a block is hit only when the view is set up on purpose (a `look` line, or a
  start point that faces one).

## Where the code is

- `crates/terrane_app/src/script_input.rs`: the parser, the runner and the report. It is engine code, so it
  names no game.
- `crates/terrane_app/src/app/script.rs`: runs each step through the app's handlers, and the checks.
- `crates/terrane_app/src/app/frame.rs`: calls `script_frame` each frame, and takes a shot when one is asked for.
- `crates/terrane_ui/src/lib.rs`: `inject_pointer` and `inject_button`, which give egui the pointer.
- `crates/terrane_app/src/app/mod.rs`: `headless()`, `give_material`, and the exit status.

Tests: `cargo test --release -p terrane_app script_input` (the parser, the key names, the wait logic).

## Click lesson: a slow frame turns `click` into no click (10 Dec)

egui drops a press held longer than 0.8 s as a click. A software-GPU (lavapipe) frame takes about 0.8 s, so a scripted `click` (which holds the button across a frame) often does nothing in a headless run. Use `mouse move X Y`, `wait 3`, then `mouse down left` and `mouse up left` on consecutive lines: both land in one frame. Hover first, as a real mouse does.

