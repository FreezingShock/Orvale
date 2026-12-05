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
4. **Debug overlay position.** Settled 5 Dec: coordinates, FPS and the F3 panel go top left (Nate). `PLATE_STYLE.md` already says top left. The F3 thread owns the overlay (MU-12).
5. **Hearthbook content.** There is no live player profile yet (the game shows a fresh sample). The calendar season is a fixed "Autumn". Unbuilt systems show locked slots.
6. **Option rows.** Confirm each row (toggle, choice, slider, key) sits on one line in `menu/options.rs`.
7. **Ping.** The older F3 note asks for "FPS/ping". Single-player has no network, so there is no ping. This is noted for the F3 thread (MU-12).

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
  - A `MOTION_PAGE` constant in `orvale_core::theme` at 0.26 s, the same as the Hearthbook page slide.
- **Look:** a page grows from 0.97 to 1.0 scale and fades in over 0.26 s. The glass sheet moves its rectangle toward the next page's size (`liquid.rs` `set_morph`).
- **Acceptance:** the morph test passes. One mid-morph capture frame (add a `+morph_<t>` preset if none exists).
- **Thread:** Menus.

### MU-5 Style rules: glass by default (Nate, 3 Dec)

- **What:** style 1 (glass) is the default for all menus. Those are the title, the pause family (seed, time, season), Options, Controls, Versions, the Hearthbook sheet, the Pack and the G mode picker. Style 2 (plate) is for the chat, toasts, tooltips, the FPS plate and season pill, the debug overlay, Hearthbook contents and key badges.
- **How:**
  - Audit each surface, using the table below. Note the file and the current style.
  - Set the default to glass in `crates/orvale_core/src/settings*`.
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
- **How:** data and sample wiring in `crates/orvale_core/src/hub/`. Drawing stays in `menu/hub.rs`. There is no drawing in `orvale`.
- **Look:** unchanged. The sheet opens in 0.24 s and closes in 0.16 s. Pages slide in 0.26 s.
- **Acceptance:** tests in `orvale` for the wiring. Captures `spawn+hub_profile` and `spawn+hub_skills` with a save fixture (not the sample).
- **Thread:** Hearthbook. Runs on Opus 5.5 low (Nate's setting for hub threads).

### MU-10 Pack and crafting

- **What:** the Pack is 36 slots (hotbar 0 to 8, bag 9 to 35 as 3 rows of 9). The gear is down the left, vertical. The world is blurred behind glass, and the hotbar stays visible. Nate's rules:
  - Crafting shows real counts, and the preview needs real counts (approved 4 Dec).
  - Missing ingredients show "need N (have M)".
- **How:** `hud/craft.rs` (the window, 300 by 380) and `hud/pack.rs`. Drag highlight and tooltips use the plate style.
- **Look:** the crafting window sits beside the Pack, centred on it, in a glass sheet with plate rows. Missing counts use a warning token from `orvale_core::theme`; if none exists, add one and state it.
- **Acceptance:** captures `hud_pack` and `hud_craft` with a bag that has partial counts. One recipe shows the missing-count line.
- **Thread:** HUD.

### MU-11 HUD layout

- **What:**
  - The hotbar is real (9 slots).
  - The season pill sits top centre.
  - Toasts sit top centre, under the pill.
  - The debug cluster (coordinates, FPS) sits top left. The F3 thread owns it (MU-12), so this plan does not touch it.
  - The chat is bottom left.
  - The FPS plate and season pill share one sharp plate (#199).
- **How:** `hud/mod.rs` and `toast.rs` for the pill and toast positions only. Leave `hud/fps.rs` and `hud/readout.rs` to the F3 thread. The season pill stays top centre, and the toasts sit under it.
- **Acceptance:** one capture showing the whole HUD at 1280 by 720 and at 1920 by 1080, with the F3 thread's top left cluster in place.
- **Thread:** HUD.

### MU-12 F3 overlay: owned by the F3 thread, not this plan

The F3 thread is implementing the top left debug cluster and the F3 panel now. Nate's 5 Dec request, relayed by the coordinator, is:

- Coordinates, FPS and the F3 panel go in the top left, not the top right.
- The F3 panel opens with a good animation, and it must work for a long list of rows.
- The panel has dividers between sections.

This plan does not plan HUD work on that overlay. Other threads leave `hud/readout.rs` and `hud/fps.rs` alone while the F3 thread works. Two notes for the F3 thread, not work items here:

- Ping is not shown, because single-player has no network.
- The engine side must stay generic (no biome names in `terrane_app`). Game facts come through a provider the game fills.

### MU-13 Chat and toasts

- **What:** keep the rules in `TOASTS.md`. Add:
  - Toasts show one line, and the detail goes to chat with "details in chat".
  - The oldest toast fades faster (`EXIT_FAST`, already there).
  - Chat command box is checked against the `chat-command-box` captures in the project files.
- **How:** `toast.rs`, `chat.rs`, `app/notify.rs`. Core rules stay in `terrane_core::toast`.
- **Acceptance:** `toast_burst` capture (a burst of 5 notices shows 3). The existing `toast_draw_cost` bench does not regress.
- **Thread:** Chat. Start after the HUD thread merges, since both touch the top of the screen.

## 3b. Second planning round (5 Dec, from Nate)

Nate asked for a creative menu inside the inventory, the Hearthbook inside the inventory with much of it resized, more icons in the bottom right, a renovated F3 menu, and renovated title, pause and Options menus. Items MU-14 to MU-20 are below. MU-12 is superseded for layout by MU-17, but the F3 thread keeps the file ownership it already has.

Rules for every item here: glass (style 1) for every sheet, plate (style 2) for chips, icons' tooltips, toasts and rows inside a sheet that need a sharp edge. Sizes are in points at 1280 by 720 unless stated. Every layout must fit 720p with no scrolling for the first screen of each page.

### MU-14 Creative menu inside the Pack

- **What:** in Creative mode only, the Pack gets a Creative tab. It browses every placeable item and tool by category, searches by name, and drags an item to a hotbar slot. Survival, Adventure and Spectator never show the tab, since Spectator has no hotbar.
- **Layout:** the Pack's tab strip (see MU-15) holds Bag and Creative. Creative is a left column of category icons (Blocks, Plants, Tools, Materials, Items; the names come from the catalogue in `crates/orvale_core/src/catalog.rs`, to confirm). Beside it: a search field at the top (a well, plate style, 28 pt high, placeholder "Search items"), then a grid of 9 by 4 slots, 36 per page, each slot 36 pt with a 4 pt gap. A page strip under the grid shows "1 / 5" with arrows.
- **Motion:** switching categories slides the grid in from the direction of the click over 0.22 s (the same slide as Hearthbook pages). The search filters as you type with no animation. A dragged item follows the cursor with a 2 pt drop shadow, and the target hotbar slot pulses once on drop.
- **Behaviour:** a creative slot is infinite and does not change the bag. Dragging onto a hotbar slot places a copy there. Right click places a copy in the first free bag slot. This is gated by the "Allow cheats" setting, the same gate as commands, so a player who has cheats off sees the tab with a locked note.
- **Acceptance:** capture `pack_creative` with the Creative tab open, and one capture with the search filtered to "stone". A test that a Survival world has no Creative tab.
- **Owned files:** `hud/pack.rs` (tab and grid), new `hud/creative.rs`, `orvale_core::catalog` (read only).
- **Thread:** Pack round 2, with MU-15.

### MU-15 Hearthbook inside the Pack

- **What:** the Pack becomes the one inventory window with tabs along its top: Bag, Creative (MU-14, Creative mode only), Hearthbook. The Hearthbook is no longer a separate full-screen sheet; its pages render in the Pack's content area. Keys stay the same: E opens the Pack on Bag, M opens it on Hearthbook, both rebindable.
- **Layout:** the Pack sheet is 640 by 460 pt, centred, with the hotbar still visible under it. The tab strip is 30 pt high across the top: three tabs of equal width, each a sharp plate tab, the active tab filled in HAZE with an Ember bar underneath (plate rule 4). Below it is a 604 by 400 content area.
- **Resizing the Hearthbook to fit:** the Hearth Level slot spans the top at 604 by 56. The hub rows drop from 96 pt slots to 64 pt slots with a 10 pt gap. Row widths become 6, 5, 3 slots (the blank row stays). The page header (back chip, icon, title, key hints) shrinks to 28 pt high. Track pages keep their 20 level slots in two rows of 10 at 40 pt each.
- **Tooltips:** unchanged plate tooltips, but they must not leave the Pack's sheet; they flip inside it near an edge.
- **Motion:** switching tabs fades the old content out and slides the new in over 0.26 s, the same as a Hearthbook page. The Pack opens in 0.24 s and closes in 0.16 s, as the Hearthbook does now.
- **Acceptance:** captures `pack_bag`, `pack_hub` (the Hearthbook as a tab) and `pack_hub_track_farming`, all at 1280 by 720 and at 1024 by 768. No element overlaps the hotbar.
- **Owned files:** `hud/pack.rs`, `orvale_game/src/menu/hub.rs` (sizes and the host), `menu/hub_storage.rs`.
- **Thread:** Pack round 2, with MU-14. It starts after MU-9 merges.

### MU-16 Bottom-right icon cluster

- **What:** the bottom right gets a row of five square icon buttons, right-aligned, 12 pt in from the corner. Today only the Hearthbook button sits there (`hub::hud_button`). Proposed order, left to right:
  1. Hearthbook (M): opens the Pack on the Hearthbook tab.
  2. Pack (E): opens the Pack on Bag.
  3. Quests: locked until the quest system exists (padlock, greyed).
  4. Map: locked until a map exists (padlock). Recommended to add when the world map is planned.
  5. Options: opens Options from the pause family. It is a shortcut, so Esc still opens pause.
- **Look:** each icon is 40 by 40 pt, a bevelled square in plate style: dark face, a lined inner border, a gold icon. Hover lifts it 2 pt and turns its edge gold, and a key hint (for example "M") sits under it in FAINT. A locked icon is MUTED and has no hover lift.
- **Motion:** on hover, the icon lifts and a gold bar grows under it over `MOTION_HOVER_MS`. On press it sinks 1 pt. Clicking a locked icon shows a toast-style note "Not built yet" (plate style, no sound).
- **Rules:** the cluster is hidden while any sheet is open, except that the Pack's own open state keeps the Pack and Hearthbook icons lit.
- **Acceptance:** capture `hud_icons` at rest and with the Hearthbook icon hovered. Each icon has a tooltip in plate style.
- **Owned files:** `hud/mod.rs` (cluster layout only), `orvale_game/src/menu/hub.rs` (`hud_button` moves into the cluster), new `hud/icons.rs`.
- **Thread:** HUD round 2, after MU-10 and MU-11 merge and after Pack round 2 merges (both touch `hud/mod.rs` and `hub.rs`).

### MU-17 F3 panel renovation (the F3 thread implements)

Current state on `main`: the top left plate holds the coordinates and the FPS. F3 opens one tall list of about 20 rows in a 300 pt panel: Where you are (Block, Chunk, Biome, Pitch, Speed, State), Aim (Target, Target cell), Setup (Mode, Season, Time, Seed, Ping, Version), Performance (Frame, Draw calls, Chunks drawn, Triangles, View distance, Mesh queue) and Memory (RAM, Of budget, Of system). It is too tall for 720p and the rows are hard to scan.

- **Ping row:** remove it. Single-player has no network (`readout.rs` says "none, no network yet"). Replace it with nothing, not a placeholder.
- **Compact mode (F3 off):** the top left plate, 210 pt wide, three lines: coordinates (block x y z), FPS with frame time, and biome. Nothing else.
- **Expanded mode (F3 on):** the plate grows into a 520 pt wide sheet in two columns. Left column: Where you are, then Aim. Right column: Performance, then Setup and Memory. Each group has a header row in CREAM Marcellus 13 pt with a 1 pt RULE divider under it (the divider Nate asked for). Rows are 16 pt high in Spectral 12 pt, label MUTED on the left and value CREAM on the right.
- **Height:** the sheet's maximum height is 480 pt (about two thirds of 720). Past that, the right column scrolls with a fade at its bottom edge. At 720p the whole list fits without scrolling only if the Setup group is trimmed to Mode, Season, Time, Seed and Version, which the plan recommends.
- **Opening motion for a long list:** the sheet unrolls from the top over 0.22 s with an ease-out curve. Its rows fade in one after another with a 12 ms stagger, capped so the last row starts by 0.20 s. Closing reverses it in 0.16 s. Scrolling a long list eases the scroll over 0.12 s. Nothing animates per frame when the sheet is still.
- **Style:** the sheet is style 1 glass, since every menu is glass. The dividers and group headers are plate rules inside it.
- **Memory group:** keep RAM, Of budget and Of system, but add a thin bar under "Of budget" that fills to the process's share of the budget, in EMBER on a SHADE track, 4 pt high.
- **Acceptance:** capture `f3_compact` and `f3_expanded` at 1280 by 720 and 1920 by 1080. A test that the expanded sheet is never taller than 480 pt. Check the open animation with the frame log, one frame per step.
- **Owned files:** `hud/fps.rs`, `hud/readout.rs` (F3 thread only).

### MU-18 Title renovation

- **What:** the title is the stacked lockup (MU-1) over the live panorama (MU-2), with a single column of buttons below it.
- **Layout:** the lockup centred in the upper third (its top at 18 percent of the screen height). The button column is 280 pt wide, centred, starting 40 pt below the lockup. Buttons, top to bottom: Play (loads the last world), New World, Worlds, Options, Versions, Quit. Each button is 44 pt high with an 8 pt gap. The version plate stays bottom left, and nothing sits bottom right.
- **Look:** glass (style 1) with the light tint from `title.rs`. The buttons are stone buttons with the hover lines from MU-6. The icon sits in the gold colour, clear of the lines (MU-3).
- **Motion:** on open, the lockup fades and rises 8 pt over 0.5 s; then the buttons fade in one after another with a 40 ms stagger. The panorama fades in from the sunset tint over 0.6 s. When Options or Versions opens, the orbit freezes (decision 6), and it resumes when the morph returns to the title.
- **Acceptance:** captures `title_rest` and `title_hover_play` at 1280 by 720 and 1920 by 1080, and a live PC check (MU-2 rules).
- **Owned files:** `menu/title.rs`, `menu/look.rs` (the title's lockup call only).
- **Thread:** Title, after MU-1 to MU-3. It is the same thread, so no conflict.

### MU-19 Pause renovation

- **What:** the pause sheet holds three chips in a row at the top (seed, time, season, as in MU-8), the horizontal lockup from MU-1 above them, then four buttons: Resume, Options, Back to Title, Quit. Back to Title and Quit both save first.
- **Layout:** the glass sheet is 360 pt wide and centred. Lockup 40 pt high at the top. Chip row 48 pt high, three chips with 8 pt gaps, each chip a bevelled plate in its colour family. Buttons in one column, 44 pt high, 8 pt gaps, Back to Title and Quit side by side at the bottom in two 170 pt buttons.
- **Motion:** the sheet morphs in from the centre (MU-4). Chips and buttons fade in with a 30 ms stagger on open. Chip hover lifts 2 pt.
- **Backdrop:** the world behind pause is dimmed to 55 percent and blurred, as glass requires. The title panorama is not used here.
- **Acceptance:** capture `pause` at 1280 by 720; save check as MU-8.
- **Owned files:** `orvale_game/src/menu/pause.rs`, `orvale_game/src/menu/morph.rs` only for the stagger.
- **Thread:** Menus round 2, after MU-8 merges.

### MU-20 Options renovation

- **What:** Options becomes a two-pane sheet: a category rail on the left and the rows of the chosen category on the right. Categories: Video, Audio, Controls, Gameplay, Interface. Controls keeps its key table and the Reset keys button.
- **Layout:** the sheet is 720 pt wide and 480 pt high, centred, so it fits 720p. The rail is 170 pt wide, with five category buttons 40 pt high, the active one filled in HAZE with an Ember bar. The content pane is 530 pt wide with a 16 pt inset. Rows follow MU-7: label left, choices right, one line each, 40 pt high. The footer across the bottom holds Back (left) and Reset to defaults (right) in 40 pt buttons, with the key hint line in FAINT.
- **Motion:** switching categories is a page change in the morph (MU-4), and the rail's gold bar slides to the new row over 0.2 s with ease-in-out. Options opens with the glass sheet growing from 94 percent over 0.24 s, the same as the Hearthbook.
- **Look:** glass (style 1) for the sheet. The rail's active item and the Ember bar are the only gold on the rail. Rows keep MU-7's colours.
- **Acceptance:** captures `options_video` and `options_controls` at 1280 by 720. A test that every category row fits 530 pt at 1024 by 768.
- **Owned files:** `orvale_game/src/menu/options.rs`, `terrane_app/src/menu/widgets.rs` (`choice_row` only, after MU-7).
- **Thread:** Menus round 2, after MU-7 merges.

### Thread placement for round 2

| Thread | Items | Needs | Model |
| --- | --- | --- | --- |
| Pack round 2 | MU-14, MU-15 | MU-9 and MU-10 merged. One thread, because both change `hud/pack.rs` | Opus 5.5 low (it edits `hub.rs`) |
| HUD round 2 | MU-16 | MU-10 and MU-11 merged, and the Pack round 2 thread merged (both touch `hud/mod.rs` and `hub.rs`) | Haiku 5.5 high |
| F3 (already running) | MU-17 | none; replaces the layout it was given | per the F3 thread |
| Title round 2 | MU-18 | MU-1 to MU-3 merged | Haiku 5.5 high |
| Menus round 2 | MU-19, MU-20 | MU-7 and MU-8 merged | Haiku 5.5 high |

Roadmap placement (the ROADMAP thread applies this, since `docs/plans/ROADMAP-next-week.md` is its file):

- Wave 2 gains MU-18 in the Title thread (B), since it is the same file.
- Wave 3 gains Pack round 2 (MU-14, MU-15) and Menus round 2 (MU-19, MU-20). HUD round 2 (MU-16) goes to Wave 4, after the Pack thread merges, since both touch `hud/mod.rs` and `hub.rs`.
- The F3 renovation (MU-17) stays with the F3 thread, which is already running and needs no wave.

## 4. Threads and order

Nate's pace is 3 or 4 code threads at once. Every thread owns its files, and two threads never edit the same file.

| Thread | Items | Owns (main files) | Model | Start |
| --- | --- | --- | --- | --- |
| Title | MU-1, MU-2, MU-3 | `menu/title.rs`, `menu/look.rs`, camera hook in `app/frame.rs` | Haiku 5.5 high (MU-2 may need Opus) | now |
| Menus | MU-4, MU-5, MU-6, MU-7, MU-8 | `menu/morph.rs`, `menu/liquid.rs`, `menu/widgets.rs`, `menu/options.rs`, `menu/pause.rs`, `menu/versions.rs` | Haiku 5.5 high | now, after Title has merged MU-1 |
| Hearthbook | MU-9 | `orvale/src/hub/`, `menu/hub.rs` | Opus 5.5 low | now |
| HUD | MU-10, MU-11 | `hud/mod.rs`, `hud/pack.rs`, `hud/craft.rs`, `toast.rs` (position only) | Haiku 5.5 high | after the Menus thread merges MU-6 |
| F3 (not in this plan) | MU-12 as relayed | `hud/fps.rs`, `hud/readout.rs` | per the F3 thread | already running |
| Chat | MU-13 | `chat.rs`, `toast.rs`, `app/notify.rs` | Haiku 5.5 high | after HUD merges |

Order inside a thread is the item order. Within Menus, MU-6 comes before MU-7 because both change `widgets.rs`.

## 5. Verification for every item

- `cargo test -p terrane_core` (must stay green) and `cargo test --release -p terrane_app` for the menu and HUD tests.
- `cargo test -p orvale_core` for hub and settings data.
- The capture preset for each item, with the PNGs posted in the project chat (max 6 per post). Nate sees every new visual.
- A live check on the PC or Mac for MU-2 and any GPU-only change. Headless Linux captures can miss GPU faults. Say in the PR that it was not seen running, if it was not.
- Both Windows and Mac build (CI checks both).

## 6. Decisions and open questions

Decisions this plan makes (the threads may change them, with reasons in the PR):

1. Remove the stone path from menus (MU-5). Glass is the only menu style.
2. The coordinates, FPS and F3 panel sit top left (Nate, 5 Dec, relayed by the coordinator). The F3 thread implements them, and this plan does not change them.
3. Ping is not shown in single-player (noted for the F3 thread).
4. The title orbit is 120 seconds per turn (MU-2). This is a placeholder.
5. The G mode picker stays glass. Nate set this on 3 Dec.
6. The live title view is capped at 30 frames a second, and the orbit freezes while Options or Versions is open (MU-2). The project coordinator decided this on 5 Dec, so the cost on laptops is accepted.

7. The Pack is the one inventory window, with Bag, Creative (Creative mode only) and Hearthbook tabs. E opens it on Bag and M on Hearthbook (MU-15).
8. The bottom-right cluster is proposed as Hearthbook, Pack, Quests (locked), Map (locked) and Options. Nate confirms the list when the HUD round 2 thread starts (MU-16).
9. The F3 expanded sheet is at most 480 pt tall, in two columns, with the Ping row removed (MU-17). The F3 thread takes this as its layout.
10. Options is a 720 by 480 two-pane sheet, and the title keeps its panorama (MU-18 to MU-20).

Open questions: the bottom-right icon list (decision 8) needs Nate's yes before the HUD round 2 thread builds it. Everything else is decided.

## 7. Not in this plan

- Launcher UI (owned by the launcher-devtools thread). This plan only fixes the logo placement, which is in MU-1.
- Animation of characters (animation-characters thread).
- Systems and mechanics (systems-mechanics thread).
- World immersion (world-immersion thread).
- Roadmap (ROADMAP thread).
