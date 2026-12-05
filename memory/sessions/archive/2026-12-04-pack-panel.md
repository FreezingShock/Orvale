# 2026-12-04 Pack panel redesign

## Made
- Pack (E) relaid out: gear slots stand in one column down the left; a dwarf cutout sits beside them, the height of the column; the 2 by 2 crafting grid, arrow and output sit top right; the bag is three rows of nine, then a gap of 14 points, then the hotbar row.
- The Pack's background is liquid glass, the same sheet the Hearthbook uses. The world behind is blurred and dimmed with the Hearthbook's scrim. The screen hotbar stays visible below the Pack.
- The cutout is a clear glass window (tint 0, no bend), framed in sharp lines with an ember tick. The dwarf is drawn after the glass (new `Frame::preview_figure`, drawn after the glass pass), so it stays sharp. Its place is worked out from the eye and the cutout rect (`hud::preview::stage`).
- Crafting window is glass too and sits centred on the Pack.
- Crafting arrow redrawn as a flat block arrow with a hard shadow.
- Recipe Book sprite redrawn as an open book with text lines, a spine and a ribbon (`crates/orvale/src/hub/sprites.rs`, key `recipes`).
- Storage page keeps its old grid numbers (`STORAGE_GRID`), so the Hearthbook's Storage page does not move.
- Pack and craft windows turn off egui's fade-in (`fade_in(false)`).
- Capture presets: `hub`, `hub_recipes`, `hub_storage` are now allowed in the capture start-view list (they were unknown names before).

## Decisions
- The Pack keeps its own hotbar row (it is where bag slots are bound) and the screen hotbar also stays visible below it. That shows the hotbar twice while the Pack is open. Remove the Pack's row if the duplicate is not wanted.
- Without glass (`TERRANE_MENU_THEME=stone`, or a GPU that cannot copy the frame), the dwarf is left out: the solid panel would cover it.

## Verified
- `cargo fmt --all -- --check` clean.
- `cargo test -p terrane_app -p orvale`: 134 and 100 pass, including new tests for the Pack fitting above the hotbar and under the time chip at 1024x768, 1280x720, 1366x768 and 1920x1080, the cutout sitting inside the panel, and the dwarf landing in the cutout at the right size.
- `cargo test -p terrane_core --test boundaries` passes.
- Headless capture on Linux (xvfb, lavapipe software Vulkan) at 1280x720: `hud_pack`, `hud_craft`, `hub_recipes`, `hub_storage`. Checked the PNGs: glass blur, cutout with a sharp dwarf, chip clear, arrow clear of the grid, hotbar row gap, Storage page unchanged.

## Not verified
- Not seen on the PC's GPU. Lavapipe is software Vulkan; the glass and the overlay pass need a look on the RTX 3060 Ti before this is called done.
- Not seen at other UI scales. The layout is in egui points and was tested at 1280x720 only in a capture.
- `cargo clippy` not run on terrane_app.

## Next
- PC: capture `hud_pack` and `hud_craft` from main after merge; check the cutout dwarf on the GPU and whether the duplicate hotbar row reads well.
- Decide whether the Pack's own hotbar row should go.
