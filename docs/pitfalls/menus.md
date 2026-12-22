# Menus, HUD and egui

Read when you touch a panel, the Hearthbook, the HUD, a tooltip or a key bind. Rules for every change are in `CLAUDE.md`.

## How to work here

- Reuse painters, colours and fonts from `docs/kb/PATTERNS.md`; do not draw a second one.
- Capture every panel you move at 1280x720, and click every row under a flag you change.

## Pitfalls

- **An Area flag also changes its children.** #635 set `interactable(false)` on the Pack's egui Area to stop a gap click,
  and the bag rows under it ignored clicks. Change an Area's flags only with a script that clicks every row under it
  (`docs/workflow/input-scripts/inventory_rows.input`).
- **A plain button can lose its click.** egui paired the press and release on different widgets, so `clicked()` stayed
  false over the creative tabs (9 Dec). For a row whose clicks must not drop, arm on `primary_pressed` and decide on
  `primary_released` (`menu/creative.rs` `tab_click`).
- **A focus request must repeat.** Focus asked for only on the frame a window opened was gone the next frame (creative
  search, 9 Dec). Request focus each frame the window has none.
- **Enter drops focus on a single-line field.** The Options search lost focus on Enter with no hits (#872). Request focus
  again after Enter when there is nothing to act on.
- **A fixed grid that overflows drops items silently.** The attribute subpage broke out of its slot loop past the panel
  bottom, so the ninth stat vanished. Size the grid from the item count and check the capture shows every item.
- **Marcellus draws 1 as I and 0 as O.** "Made 1" read "Made I" on the recipe viewer. Draw numerals in Spectral.
- **Merge main before touching footer_slots.** Bags and collections threads both edited book.rs footer code and the second PR conflicted on FootSlot variants. Instead: Merge fresh origin/main right before pushing any Hearthbook footer change and keep every FootSlot variant.
- **Check a 7x7 glyph at tile size.** The first page-swap glyph looked fine in the editor but overflowed or read thin at tile size; Nate called it weak. Instead: Render the glyph in a capture at real size, with the heads 5 tall, before committing.
- **A plain bind is dead while Ctrl is held.** Ctrl+Q read Ctrl inside the Drop action, but a bind with no modifier never fires with Ctrl down, so it did nothing (#1836). Instead: Give a modifier variant its own Map method (see drop_press) and test it through the Map.
- **egui fades an Area in over its first frames.** A capture taken straight after a panel opens shows it faded (the Pack looked faded on the PC). Set `.fade_in(false)` on a panel that opens and closes with a key, as the Pack and the crafting window do.
- **A panel drawn into a reserved paint slot can vanish.** The title screen's button panel (`look::panel_frame`,
  which sets a slot after its content) never appeared in the capture, while the pause panel in an `Area` did. Use
  `look::panel_box` (a known size, shapes painted first) for a panel whose size you can compute, and keep the slot
  version for panels whose size is only known after their content.
- **Glass draws after the world, and egui draws after glass.** A figure inside a clear glass cutout is blurred if it is drawn in the world. Draw it with `Frame::preview_figure` (a pass after the glass) so it stays sharp.
- **UI mockups said FARCAIRN** until the Orvale look rename (30 Nov 2026). Retitled; check any new mockup for the old name.
- **Glass layer opacity does not fade the blur.** A menu layer's opacity faded only the panel tint, so opening the Hearthbook from play showed the world blurred at full strength while the panel was still faint: a gray layer over it. Fixed in #551 by a per-panel fade in glass.rs, glass.wgsl and menu/liquid.rs (headless only; GPU look not yet checked). Instead: Give every glass panel a fade that the shader applies to the whole output. Do not fade only the tint.
- **Area background takes clicks and lifts the layer.** A full-size egui Area is clickable on its empty background. A click there moved the Pack above the Hearthbook, which then stopped taking clicks. Instead: Set .interactable(false) on a background Area whose children have their own widgets, and test the click on empty space.
- **Measure and draw a label in the same font.** The health bar value was measured in the number face but drawn in Spectral, so the label's width and its paint did not match. Caught by eye in the 3x capture, not by a test. Instead: Measure and paint with one font call (look::number_font / paint_digits). Check the 3x crop of every label you touch.
- **Side bar anchored to the screen centre fell off-screen.** Placing the beside-hotbar bar centred on the hotbar's middle put its bottom 18 px below a 720 px screen. Unit tests passed; only the capture showed it. Instead: Anchor a side element to a screen edge it hangs from (here the hotbar's bottom), and assert it is inside the screen in a unit test.
- **Shared row helper trusted each caller's label offset.** Hearthbook passed a label x 26 pt from the row's edge, under a 28 pt icon box, so the label sat under the icon. Each caller set its own offset, and none checked it. Checked by a headless capture, not a unit test. Instead: Let the shared helper enforce the minimum gap (stat_row now clamps the label to ICON_BOX + ICON_GAP). Check a shared row with a capture of a real hover card, since the unit tests do not reach the layout.
- **Hearthbook stacked header takes one chip.** The Calendar page passed both header chips (Season, Time) to the stacked header; at 1280x720 the wide Season chip overlapped the page icon and, in the one-line header, covered the title (headless capture, 10 Dec). Instead: Pass at most one short chip to a Hearthbook header, and put anything wider in the page body. A stacked header leaves about 134 pt of body at 1280x720 (HEAD_STACK_H 70, FOOT_H 46), so size custom pages to that.
- **Font change broke a fixed label band.** Raising Hearthbook labels from 11 px to 14 px made the names overlap: the name band is a fixed 13 px tall and the tiles are about 75 px apart, and the layout test did not cover widths. Instead: Before changing a label's size, grep its fixed heights and widths (LABEL_H, pitch) and capture the screen. A taller band failed the layout test at 262 px; shorter names fixed it.
- **The HUD hotbar under the glass is the first Slot::Hotbar in hud.slots.** A shift-click flight aimed at the first matching Slot::Hotbar flew to the blurred HUD hotbar, not the Pack's row (PR #990). Instead: Search hud.slots with .rev() for the Pack's own slot; the Pack draws after the HUD hotbar.
- **egui texture changes must reach the renderer, even on a frame that is not drawn.** `Ui::run` took the frame's texture delta, and `draw` returns before `paint` when the surface cannot be acquired (macOS, first frames). The next `run` overwrote it, so the full font upload was lost and a later partial update failed with "Tried to update a texture that has not been allocated yet". Dropping an unapplied `TexturesDelta` also panics in debug builds (epaint). Instead: Keep the texture changes in a queue on the layer until `paint` applies them (`terrane_ui` `carry`, test `unpainted_frames_keep_the_first_texture_upload`). Never clear the pending delta to hide a frame.
- **egui Id::new is deprecated in the launcher's eframe.** Id::new warns in eframe 0.37 and the launcher uses Id::unique everywhere. Warnings do not fail CI, so it only shows in the build log. Instead: Use egui::Id::unique(("name", key)) for ids in the launcher.
- **CSS border on a cut corner.** A border on an element with clip-path is cut off at the corner, so the stroke breaks on the diagonal. Instead: Paint the stroke as the background and the fill as a layer 1 px smaller: --o and --f in site/css/controls.css.
- **Glyph font sits left of its cell in a browser.** The Codex glyph font gives every glyph a zero side bearing, so browsers push the ink to the left edge and icons look crooked. Instead: Write the real left bearing (xMin) and centre the ink, as icon_font in tools/site/build.py does.
- **Glass is not clipped by a scroll area.** Milestones drawn with panel_frame in the Updates list ran out under the panel and Back, because a glass sheet ignores the ui clip rect (21 Dec). Instead: Inside a scroll area draw flat fills, or intersect the sheet with ui.clip_rect().
- **Store a CollapsingState after toggle.** egui 0.38 show_body_unindented only stores a state that is part way, so toggle() on an open one was lost and the header did nothing. Instead: Call state.store(ctx) right after state.toggle(ui).
