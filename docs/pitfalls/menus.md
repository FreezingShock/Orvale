# Menus, HUD and egui

Read when you touch a panel, the Hearthbook, the HUD, a tooltip or a key bind. Rules for every change are in `CLAUDE.md`.

## How to work here

- Reuse painters, colours and fonts from `docs/kb/PATTERNS.md`; do not draw a second one.
- Capture every panel you move at 1280x720, and click every row under a flag you change.

## Pitfalls

- **Area flags and backgrounds.** `interactable(false)` on the Pack's Area also killed the rows under it (#635), and a clickable empty background lifted the Pack over the Hearthbook. Change flags only with a script that clicks every child and the empty space (`inventory_rows.input`).
- **A plain button can lose its click.** egui paired press and release on different widgets. Where a click must not drop, arm on `primary_pressed`, decide on `primary_released` (`menu/creative.rs` `tab_click`).
- **Focus does not stick.** Focus asked once on open is gone next frame, and Enter drops it on a single-line field. Request it while the window has none, and again after an Enter that does nothing.
- **A fixed grid drops items silently.** Size the grid from the item count and check the capture shows every item.
- **Numerals in Marcellus read as letters.** 1 draws as I, 0 as O. Draw numbers in Spectral.
- **Fixed label sizes overflow.** A bigger font, a second header chip, or a side element centred on the screen broke a fixed band or ran off 1280x720. Grep the fixed sizes (LABEL_H, HEAD_STACK_H), allow one short header chip (~134 pt body), anchor side elements to an edge, and capture it.
- **Measure and paint with one font call.** A value measured in one face and drawn in another does not line up (`look::number_font`, `paint_digits`). Let shared rows enforce their own minimum gap (`stat_row`), and check a real hover card.
- **A plain bind is dead while Ctrl is held.** Give a modifier variant its own Map method (`drop_press`) and test it through the Map (#1836).
- **Panels that fade or vanish.** An Area fades in over its first frames (`.fade_in(false)` on key-toggled panels). `panel_frame`'s reserved slot can vanish: use `panel_box` when the size is known.
- **Glass ignores order, clips and opacity.** Glass draws after the world: draw a figure behind it with `Frame::preview_figure`. It ignores scroll clip rects (use flat fills there), and layer opacity does not fade its blur (the shader must fade the whole panel).
- **Store a CollapsingState after toggle.** egui 0.38 only stores part-way states: call `state.store(ctx)` after `toggle`.
- **Check a new glyph at tile size.** Capture it at real size, heads 5 tall; one that read fine in the editor was called weak.
- **Two shared lists bite on merge.** Merge fresh `origin/main` before pushing a Hearthbook footer change and keep every `FootSlot`. In `hud.slots`, search `.rev()` for the Pack's own slot; the first `Slot::Hotbar` is the HUD's.
- **Browser glyphs and cut corners.** For the site: write a real left bearing and centre the ink (`tools/site/build.py`), and paint a cut-corner stroke as a background layer, not a `border` (`site/css/controls.css`).
- **egui Id::new warns in the launcher.** Use `egui::Id::unique(("name", key))`.
- **An egui Area takes every pointer from its corner to its content.** The seven HUD buttons each had an Area at the screen's corner, so the last lay over the rest and only it took clicks Instead: Give the Area its content's own corner (fixed_pos(rect.min), constrain(false)), and test a click on each
