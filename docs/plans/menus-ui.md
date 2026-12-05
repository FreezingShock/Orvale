# Menus and UI polish: plan

Status: plan only, written 5 Dec 2026 from `main` at 812bb7f. No code was started from it. Owner: Nate.
Each work item says what, how (files), what it looks like, acceptance, and which thread takes it. Threads own their files.
Nothing here changes a fixed point in `CLAUDE.md`. Glass and plate are the two styles; the rules are in `docs/game/PLATE_STYLE.md` and `docs/game/ORVALE_LOOK.md`.

## 1. What is already on main

Do not rebuild these. Extend them.

- **Morph:** `crates/orvale_game/src/menu/morph.rs` (layers with value and target) and `crates/terrane_app/src/menu/liquid.rs` (glass sheets). Title, pause, seed, time, season, Options and Versions are pages of one morph.
- **Buttons:** `crates/terrane_app/src/menu/widgets.rs` already has the orange hover rules, lift and press.
- **Hearthbook:** `crates/orvale_game/src/menu/hub.rs` (1674 lines) has Nate's layout, tooltips, level tracks and page slides. It is not yet seen on the PC GPU.
- **Pack:** `crates/terrane_app/src/hud/pack.rs` has 36 slots (hotbar 0 to 8, bag 9 to 35), a blurred world behind glass, the hotbar still visible, and the player preview facing the cursor (`hud/preview.rs`).
- **Toasts and chat:** `docs/game/TOASTS.md` covers the rules (3 visible, 6 alive, 0.22 s in, 3 s hold, 0.30 s out). `chat.rs` uses the plate style.
- **Plate style:** `crates/terrane_app/src/menu/plate.rs`.
- **Logo:** `look::logo_mark` and `look::lockup_horizontal` in `crates/terrane_app/src/menu/look.rs`.
- **Versions cards:** `crates/orvale_game/src/menu/versions.rs`, opened from the version plate on the title.

## 2. Gaps found by reading the code (check before building)

1. **Title logo.** `menu/title.rs` (about line 85) draws `look::logo_mark` and its own wordmark with a stepped shadow. There is no stacked lockup in `look.rs`, so Nate's 3 Dec choice (stacked lockup on the title) is not in code yet.
2. **Title backdrop.** `title.rs` paints a sunset tint and a stone wash (`panorama`, `sunset`). It does not show a live view of the plaza. Nate wants a live camera.
3. **Menu style default.** The header of `menu/pause.rs` still says the pause panels are "stone panels ... or liquid glass". Nate's rule is glass by default for every menu. Confirm the setting's default and the G mode picker's style.
4. **Debug overlay position.** `docs/game/PLATE_STYLE.md` puts the FPS plate top left. Nate's 4 Dec note says the debug overlay is top right only. Settle this in MU-11.
5. **Hearthbook content.** There is no live player profile yet (the game shows a fresh sample). The calendar season is a fixed "Autumn". Unbuilt systems show locked slots.
6. **Option rows.** Confirm each row (toggle, choice, slider, key) sits on one line in `menu/options.rs`.
7. **Ping.** The F3 note asks for "FPS/ping". Single-player has no network, so there is no ping. Show frame time instead (see MU-12).

## 3. Work items

### MU-1 Logo placement (Nate, 3 Dec)

- **What:** the title shows the stacked lockup (mark over wordmark). The pause menu shows the horizontal lockup (mark beside wordmark). The launcher uses the horizontal lockup too, but the launcher thread owns that.
- **How:** add `look::lockup_stacked(painter, rect, mark_h, word_size)` next to `lockup_horizontal` in `crates/terrane_app/src/menu/look.rs`. In `title.rs`, replace the separate mark and wordmark with that one call. Confirm the pause family calls `lockup_horizontal`. Keep one function per lockup, so a new logo is one edit.
- **Look (proposed):** stacked: mark centred, its height 1.6 times the wordmark's cap height, a gap of 0.35 times the mark height, then ORVALE in Marcellus, cream, with the stepped shadow. Horizontal: mark height 1.2 times cap height, gap 0.4 times mark height, vertically centred on the wordmark.
- **Acceptance:** title and pause captures show the right lockup. No other screen changes. Lockup sizes do not shift the title buttons.
- **Thread:** Title (MU-1 to MU-3).

### MU-2 Title: live panorama

- **What:** replace the painted sunset with a live view of the spawn plaza. The camera sits about 5 blocks above the plaza cairn and makes a slow 360 degree orbit. Nate's words: "live, camera ~5 blocks above the plaza cairn doing slow 360s".
- **How:**
  - Engine (`terrane_app`): add a generic menu camera override, a pose the frame loop uses for the world render while the title is open. It must not name the game. Likely places: `app/frame.rs` and the camera code under `render/`.
  - Game (`orvale_game`): the title sets the pose from the cairn's position (a game fact) and advances the orbit.
  - Orbit: 120 seconds per turn (placeholder), with an eased start.
  - Cost: the plaza is already loaded at spawn, so the extra work is the render itself. Cap the title frame rate, and measure with `frame log` (`TERRANE_FRAME_LOG_SETTLED`) before and after.
- **Look:** the live view is at full brightness under the light tint from `title.rs` (`PANORAMA_TOP`, `PANORAMA_BOTTOM`), with no blur, so the spawn view stays readable. The mark and wordmark sit in the upper third. Shade stays blue-purple.
- **Acceptance:** a `title` capture preset (add it if `docs/REFERENCE.md` has none) at two orbit angles. The frame time with the title open is written in the PR. Live check on the PC or Mac, because the headless capture can miss GPU-only faults.
- **Thread:** Title. Risk: the largest GPU cost in this plan. Cap at 30 frames a second and freeze the orbit while Options or Versions is open (decision 6). Report the measured frame time in the PR.

### MU-3 Title: buttons and Versions

- **What:** gold icons on title buttons sit clear of the hover lines. The top left of the button gradient turns into orange (Nate, #196). A "Versions" button is on the title list. The version plate bottom left stays as a shortcut.
- **How:** `title.rs` (button rows), `widgets.rs` (icon offset when hover lines show), `versions.rs` (already a morph page, `Page::Release`).
- **Look:** icons are gold (EMBER). Their offset clears the lines by at least 6 points. Hover lines are the same as every stone button (MU-6).
- **Acceptance:** capture of the title at rest and with one button hovered. Versions opens as a morph page and goes back to Title on Esc.
- **Thread:** Title.

### MU-4 Menus: liquid, tweened, spammable morphs (Nate, 4 Dec)

- **What:** every change between title, pause, seed, time, season, Options, Controls and Versions is a liquid glass morph. Clicks can be repeated fast. Each click reverses smoothly from where the morph is.
- **How:** `morph.rs` already keeps value and target per layer, and a test covers going back mid-fade. Add:
  - A test that clicks Options and Back 20 times in one second. It must leave at most 2 live layers and end on the target.
  - The target page takes input at once. Leaving pages ignore input.
  - A `MOTION_PAGE` constant in `orvale::theme` at 0.26 s, the same as the Hearthbook page slide.
- **Look:** a page grows from 0.97 to 1.0 scale and fades in over 0.26 s. The glass sheet moves its rectangle toward the next page's size (`liquid.rs` `set_morph`).
- **Acceptance:** the morph test passes. One mid-morph capture frame (add a `+morph_<t>` preset if none exists).
- **Thread:** Menus.

### MU-5 Style rules: glass by default (Nate, 3 Dec)

- **What:** style 1 (glass) is the default for all menus. Those are the title, the pause family (seed, time, season), Options, Controls, Versions, the Hearthbook sheet, the Pack and the G mode picker. Style 2 (plate) is for the chat, toasts, tooltips, the FPS plate and season pill, the debug overlay, Hearthbook contents and key badges.
- **How:**
  - Audit each surface, using the table below. Note the file and the current style.
  - Set the default to glass in `crates/orvale/src/settings*`.
  - Recommended: remove the stone path from menus, since Nate asked for one glass default. This is one decision for the Menus thread to make and state in the PR.
- **Audit table (to fill in the thread):**

| Surface | Wanted | File | Status |
| --- | --- | --- | --- |
| Title | glass | `menu/title.rs` | check |
| Pause family, seed, time, season | glass | `menu/pause.rs` | stone path in header, check |
| Options, Controls | glass | `menu/options.rs` | check |
| Versions | glass | `menu/versions.rs` | check |
| Hearthbook sheet | glass | `menu/hub.rs` | in place |
| Hearthbook contents | plate | `menu/hub.rs` | in place |
| Pack | glass | `hud/pack.rs` | in place |
| Crafting window | glass sheet, plate rows | `hud/craft.rs` | check |
| G mode picker | glass | `app/switcher.rs` | check |
| Chat, toasts, tooltips | plate | `chat.rs`, `toast.rs` | in place |
| FPS plate, season pill, debug overlay | plate | `hud/fps.rs`, `hud/readout.rs` | check placement |

- **Acceptance:** every "check" row is marked in the PR. A capture of each menu shows the glass sheet.
- **Thread:** Menus.

### MU-6 Button hover and press (Nate, 4 Dec)

- **What:** on hover, two orange lines sit either side of the label. They grow outward with an eased start and stop, and fade outward at the end. The label turns orange. Resume keeps its fill and gets the lines too.
- **How:** `widgets.rs` already has the hover rules (`hot` easing, `MOTION_HOVER_MS`). Check them against the spec: line length, grow time, fade. Add a single helper, `hover_lines(painter, rect, t)`, that every button calls.
- **Look (proposed):** lines 2 points thick, in orange. At full hover each line reaches 12 points out from the label's edge. Grow time is `MOTION_HOVER_MS` with an ease in-out curve. Fade out over the last 30 percent.
- **Acceptance:** three captures of one button: rest, mid-hover, full hover. Resume shows its fill and both lines.
- **Thread:** Menus. Do this before MU-7, since both change `widgets.rs`.

### MU-7 Options: one line per row (Nate, 3 Dec)

- **What:** each option row is one line. The label is left, aligned at a 16 point inset. The choices are on the right. The active choice is gold (EMBER). A hovered choice is a lighter gold. Others are gray (MUTED). Sliders (for example the memory slider in MiB) and key rows follow the same line.
- **How:** `options.rs` and a single `choice_row` helper in `widgets.rs`. Row height 40 points.
- **Acceptance:** no row wraps at 1024 by 768 or at 960 by 640. A capture of the Options page and of Controls.
- **Thread:** Menus.

### MU-8 Pause

- **What:** the chips for seed, time and season are bigger, clickable, and themed in their colour family. They have no orange divider. The buttons are Resume, Options, Back to Title and Quit. Back to Title and Quit both save first.
- **How:** `pause.rs` (`CHIP_H` is 48, the chips exist). Remove any divider. Fix the stale header comment. Confirm both save paths call the save before the page change.
- **Acceptance:** a pause capture at 1280 by 720. A save check: the world file's timestamp changes on Back to Title and on Quit.
- **Thread:** Menus.

### MU-9 Hearthbook (M)

- **What:** keep the layout as it is. Wire the content to real data:
  - Profile and Hearth Level read the player save (per-world save, #267).
  - The Skills page reads the six button skills and their levels from the buttons save (`docs/game/BUTTONS.md`).
  - The calendar season follows the sky clock instead of the fixed "Autumn". This depends on the clock exposing the season.
  - Locked slots keep their designed content.
- **How:** data and sample wiring in `crates/orvale/src/hub/`. Drawing stays in `menu/hub.rs`. There is no drawing in `orvale`.
- **Look:** unchanged. The sheet opens in 0.24 s and closes in 0.16 s. Pages slide in 0.26 s.
- **Acceptance:** tests in `orvale` for the wiring. Captures `spawn+hub_profile` and `spawn+hub_skills` with a save fixture (not the sample).
- **Thread:** Hearthbook. Runs on Opus 5.5 low (Nate's setting for hub threads).

### MU-10 Pack and crafting

- **What:** the Pack is 36 slots (hotbar 0 to 8, bag 9 to 35 as 3 rows of 9). The gear is down the left, vertical. The world is blurred behind glass, and the hotbar stays visible. Nate's rules:
  - Crafting shows real counts, and the preview needs real counts (approved 4 Dec).
  - Missing ingredients show "need N (have M)".
- **How:** `hud/craft.rs` (the window, 300 by 380) and `hud/pack.rs`. Drag highlight and tooltips use the plate style.
- **Look:** the crafting window sits beside the Pack, centred on it, in a glass sheet with plate rows. Missing counts use a warning token from `orvale::theme`; if none exists, add one and state it.
- **Acceptance:** captures `hud_pack` and `hud_craft` with a bag that has partial counts. One recipe shows the missing-count line.
- **Thread:** HUD.

### MU-11 HUD layout

- **What:**
  - The hotbar is real (9 slots).
  - The season pill sits top centre.
  - Toasts sit top centre, under the pill.
  - The debug cluster (coordinates, FPS, frame time) sits top right (MU-12).
  - The chat is bottom left.
  - The FPS plate and season pill share one sharp plate (#199).
- **How:** `hud/mod.rs`, `hud/fps.rs`, `hud/readout.rs`, `toast.rs`. Move the FPS plate to top right, matching Nate's 4 Dec note. This is a change from `PLATE_STYLE.md`, so update that doc in the same PR.
- **Acceptance:** one capture showing the whole HUD at 1280 by 720 and at 1920 by 1080.
- **Thread:** HUD.

### MU-12 F3 overlay and debug cluster

- **What:**
  - With F3 off, the top right shows the player's coordinates above the FPS and frame-time plate.
  - With F3 on, an expanded plate panel opens below it. Sections:
    - Position: block, chunk, yaw and pitch.
    - World: seed, season, time of day, biome (game supplied).
    - Performance: FPS, frame time (average and worst of the last second), chunk queue, draw calls.
    - Render: adapter name and wgpu version (24).
  - Ping is dropped, since there is no network in single-player.
- **How:** engine side in `terrane_app` (position, chunk, FPS, frame time, queue, adapter). These are generic, with no game names. Game side in `orvale_game`: biome, season and time come through a small provider trait the engine calls. The engine never names a biome.
- **Look:** plate style. Labels in MUTED, values in CREAM, one line per row, 14 point type.
- **Acceptance:** F3 toggles (rebindable, as every key is). Capture `f3` at rest and with F3 open. Matches the existing `f3-debug/` references in the project files in layout, not in content.
- **Thread:** HUD.

### MU-13 Chat and toasts

- **What:** keep the rules in `TOASTS.md`. Add:
  - Toasts show one line, and the detail goes to chat with "details in chat".
  - The oldest toast fades faster (`EXIT_FAST`, already there).
  - Chat command box is checked against the `chat-command-box` captures in the project files.
- **How:** `toast.rs`, `chat.rs`, `app/notify.rs`. Core rules stay in `terrane_core::toast`.
- **Acceptance:** `toast_burst` capture (a burst of 5 notices shows 3). The existing `toast_draw_cost` bench does not regress.
- **Thread:** Chat. Start after the HUD thread merges, since both touch the top of the screen.

## 4. Threads and order

Nate's pace is 3 or 4 code threads at once. Every thread owns its files, and two threads never edit the same file.

| Thread | Items | Owns (main files) | Model | Start |
| --- | --- | --- | --- | --- |
| Title | MU-1, MU-2, MU-3 | `menu/title.rs`, `menu/look.rs`, camera hook in `app/frame.rs` | Haiku 5.5 high (MU-2 may need Opus) | now |
| Menus | MU-4, MU-5, MU-6, MU-7, MU-8 | `menu/morph.rs`, `menu/liquid.rs`, `menu/widgets.rs`, `menu/options.rs`, `menu/pause.rs`, `menu/versions.rs` | Haiku 5.5 high | now, after Title has merged MU-1 |
| Hearthbook | MU-9 | `orvale/src/hub/`, `menu/hub.rs` | Opus 5.5 low | now |
| HUD | MU-10, MU-11, MU-12 | `hud/*`, `toast.rs` (position only) | Haiku 5.5 high | after the Menus thread merges MU-6 |
| Chat | MU-13 | `chat.rs`, `toast.rs`, `app/notify.rs` | Haiku 5.5 high | after HUD merges |

Order inside a thread is the item order. Within Menus, MU-6 comes before MU-7 because both change `widgets.rs`.

## 5. Verification for every item

- `cargo test -p terrane_core` (must stay green) and `cargo test --release -p terrane_app` for the menu and HUD tests.
- `cargo test -p orvale` for hub and settings data.
- The capture preset for each item, with the PNGs posted in the project chat (max 6 per post). Nate sees every new visual.
- A live check on the PC or Mac for MU-2 and any GPU-only change. Headless Linux captures can miss GPU faults. Say in the PR that it was not seen running, if it was not.
- Both Windows and Mac build (CI checks both).

## 6. Decisions and open questions

Decisions this plan makes (the threads may change them, with reasons in the PR):

1. Remove the stone path from menus (MU-5). Glass is the only menu style.
2. The FPS plate moves to top right (MU-11), following Nate's 4 Dec note over the older top-left note in `PLATE_STYLE.md`.
3. Ping is dropped (MU-12).
4. The title orbit is 120 seconds per turn (MU-2). This is a placeholder.
5. The G mode picker stays glass. Nate set this on 3 Dec.
6. The live title view is capped at 30 frames a second, and the orbit freezes while Options or Versions is open (MU-2). The project coordinator decided this on 5 Dec, so the cost on laptops is accepted.

Open questions: none.

## 7. Not in this plan

- Launcher UI (owned by the launcher-devtools thread). This plan only fixes the logo placement, which is in MU-1.
- Animation of characters (animation-characters thread).
- Systems and mechanics (systems-mechanics thread).
- World immersion (world-immersion thread).
- Roadmap (ROADMAP thread).
