# Menus and launcher: stepped depth in the Orvale look

Status: Decided (3 Dec 2026, thread "Overhaul game menus in artifact style"). Seen in capture mode on Linux
(lavapipe), not on the PC GPU.

## Decisions
- **Hard, stepped shadows, no blur.** Raised faces sit on a `SHADE` copy of their shape, moved down `SHADOW_STEP` (5 px);
  panels drop `PANEL_SHADOW` (8 px). Launcher panels use egui's shadow with blur 0.
- **Hover lifts `LIFT` (2 px); press sinks `BUTTON_PRESS_DROP` (2 px).** Separate animations, so a press no longer cancels
  the lift. The button's slot is `LIFT + BUTTON_HEIGHT + SHADOW_STEP` tall, so a hover never moves the layout.
- **Faces have a lit top line and a shaded foot** (`look::bevel`). Panels have a `PANEL_HI` band and a double frame
  (outer `STROKE`, inner `RULE`).
- **Carved for input:** text fields, slider rails and toggle tracks sit in `SHADE`.
- **Primary hover is `GLOW`,** not `FIRST_LIGHT` (the artifact's spec).
- **Logos (Nate, 3 Dec 2026):** the title screen uses the stacked lockup (mark over wordmark). The pause menu and the
  launcher use the horizontal lockup (`look::lockup_horizontal`, `ui::lockup_horizontal`). The mark is the 16-grid
  geometry from `brand/logo/build_logo.py` (PR #106, `MARK16`), copied into `theme::CAIRN_DETAILED`. The wordmark is live
  Marcellus text, not the outlined SVG, so it is close but not pixel-identical.
- **Logo slot:** `look::logo_mark` (menus) and `ui::logo_mark` (launcher) are the only places the mark is drawn. The
  logo thread (PR #106) replaces that function, and the wordmark stays a per-screen call.
- **Launcher:** flat-band sunset behind the round button, rim and shadow under the button, text 14 px minimum,
  controls outlined in `STROKE`.

## Why
- Nate asked for more 3D depth, shadows, better borders and hover, and richer colour, carried over from the
  stat-loop artifact's HUD rules. Stepped, unblurred shadows keep the Orvale look (flat colour, no gradients on UI).

## Not decided
- Whether the title's ridge silhouettes stay (not added; the sunset and panel carry the depth for now).
- The launcher still uses egui 0.37 and the game uses 0.31, so the two keep separate copies of the drawing helpers.
  Move them into one module when both use the same egui.
