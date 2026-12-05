# HUD: sprint bar under the HUD, spacing, equipped-item title (4 Dec 2026)

**Asked by:** Nate, via the coordinator, with a screenshot: the first-person hand drew in front of the sprint bar; the
sprint bar sat too close to the hotbar; equipped items need a title above the middle of the hotbar that moves in
smoothly.

## What changed

- **Draw order.** The flat screen shapes (sprint bar, crosshair) were drawn in the main pass, under the first-person
  hand's own pass. They now draw in their own pass after the hand (`render/draw.rs`, "screen"). The depth buffer is kept,
  so nothing else moves. `actor.rs` splits `draw` (world shapes only) from `draw_screen`, and `has_screen` tells the
  renderer when to open the pass. The egui HUD (hotbar, title) already drew after everything.
- **Spacing.** The sprint bar sits 16 points above the hotbar's top edge. It used to sit about 6 points from it. The
  offset is in egui points times the pixels-per-point (`window scale factor * gui_scale`), so it holds at any window
  size. The old formula used a fixed pixel offset, which put the bar over the hotbar at 720 px tall.
- **Equipped-item title** (`hud/item_title.rs`). When the selected hotbar key changes, or the item in it changes, the name
  shows in the sharp plate (`menu/plate.rs`) centred 8 points above the hotbar. It fades in, holds 1.6 s, and fades out.
  An empty slot shows nothing. The title never shows at launch.
- **Sprint bar lift.** While the title is up, the sprint bar eases up 34 points, out of the title's way, and settles back
  when the title goes. The ease is an exponential in time (rate 12 per second) and the fade is rate 9.
- **Names.** The item name comes from `app/frame.rs` (`held_name`): the material's name, or the gear's name. Gear shows its
  base name, not a reforged name. The Pack's tooltips still show the full name.
- **Capture.** The `hud_title` preset pins the title up, so the shot shows it. `pin` is off for every other preset.

## Verified

- `cargo fmt --all -- --check`, `cargo build --release -p terrane_app` (no warnings), `cargo test --release -p terrane_app
  item_title` (5 unit tests: launch, a new slot shows then fades, an empty slot hides, a pinned title stays, a bad step is
  ignored).
- Headless capture (software Vulkan): `hud_title` shows "Oak Axe" centred above the hotbar, with the sprint bar not in
  that shot. `dwarf_third_person` shows the sprint bar at its new height, 16 points above where the hotbar's top would be.

## Not verified

- **The hand over the sprint bar.** Headless captures never show the sprint bar and the first-person hand together, so the
  layering is checked by the draw order only. It needs a look on the PC: sprint in first person and check that the bar
  sits on top of the hand.
- **The lift while the title shows.** The lift and the title were not captured together. The geometry puts the lifted bar
  16 points above the title's top edge.
- **Windows and Mac builds:** CI covers both.
