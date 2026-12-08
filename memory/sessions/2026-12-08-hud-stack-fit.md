# HUD stack: title, vitals row and shift bar fit (8 Dec 2026)

## Made
- `crates/terrane_app/src/hud/stack.rs` (new): one layout for the strip above the hotbar. It gives the vitals row, the
  shift bar's slot and the item title their heights and sides. Shift bar placement is a `Placement` enum: `Stack`
  (default), `Ring`, `Beside`.
- `hud/item_title.rs`: the title sits above `stack::title_bottom`. Its lift-out-of-the-way code is removed, since the
  bar no longer moves.
- `app/character.rs`: `sprint_bar` draws the bar on the placement's axis (or as a ring). It takes the egui screen
  rectangle in points, and `ppp` converts to pixels.
- Captures: `hud_shift_stack`, `hud_shift_ring`, `hud_shift_beside`, `hud_stack_all` (title pinned, shift bar at half).
- Decision: `memory/decisions/2026-12-08-shift-bar-placement.md` (Planned).

## Verified
- `cargo build --release -p orvale_game` on Linux (release, ~20 s incremental).
- `cargo test --release -p terrane_app -- stack`: 3 layout tests pass. They check the stack order (title, bar, vitals,
  hotbar) with one gap each and no overlap, and that the side bar stays clear of the vitals row and on screen.
- `cargo test --release -p terrane_core`: 246 passed.
- Headless captures on Linux (lavapipe via xvfb): the four presets above, viewed in full. The title, the bar and the
  vitals row no longer overlap. The side bar sits beside the hotbar's left end. The ring sits on the crosshair.
- Captures saved to /mnt/project-files/hud-stack/.

## Not verified
- Not seen on Nate's PC GPU. Headless capture is software rendering. The GPU check is pending after merge.
- The hover tooltip (`hud_tip`, follows the pointer) is not moved. It can still cover the vitals row when the pointer
  is on the hotbar. The next PR can set its anchor above the stack.
- Shift-bar placement is a choice for Nate. The default is `Stack`. Ring and Beside show only in their capture presets.
- The before state was checked by geometry, not by a before-capture.

## Next
- Nate picks a shift-bar placement (decision file). Then set `DEFAULT` in `hud/stack.rs` and mark the decision Decided.
- Anchor the hover tooltip above the stack when the pointer is on the hotbar.
