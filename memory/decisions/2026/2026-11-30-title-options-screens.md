# Title screen and options: one style, custom controls

Status: Decided

**Decision:** The game now opens on a title screen (Play, Options, Quit). Options has two tabs, Graphics and
Controls, and is shared by the title screen and the pause menu. Every control in the menus is drawn by the game
(`crates/terrane_app/src/menu/widgets.rs`): stone buttons, switches, sliders with a stone knob, tabs and headings.
None of them uses egui's stock widgets.

**Why:** Nathan asked for one distinctive style across the title and options, with custom sliders, buttons and
toggles, built on the pause menu already on main.

**How to apply:**
- Look and type come only from `orvale::theme` (see `docs/game/ORVALE_LOOK.md`): STROKE for control outlines,
  EMBER_PRESSED for pressed primary buttons, the SIZE_* tokens, nothing under 14 px, and no italics (Spectral has
  no italic face here).
- The sky gradient is the only gradient, on the title screen. Everything else is flat.
- Each control takes a `force` state. The gallery uses it to capture hover, press and disabled without pointer
  input. Keep that path when adding controls.
- Capture presets for every screen: `title`, `pause_menu`, `seed`, `options`, `options_controls`, `gallery`,
  `gallery_sliders`. A preset that names no menu shows the plain world.
- Menus are egui 0.31 code in `terrane_app`, drawn through `terrane_ui` (see `2026-11-30-in-game-text-egui.md`).
- Game text stays in `terrane_app`. The engine crates have none.
- Not built yet: a keyboard focus ring (FOCUS_WIDTH is in the theme, but nothing draws it), and the title-screen
  panorama, which is a later task.
