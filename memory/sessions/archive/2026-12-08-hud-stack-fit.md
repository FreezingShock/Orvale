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
- The before state was checked by geometry, not by a before-capture.

## Next
- Anchor the hover tooltip above the stack when the pointer is on the hotbar.

## Update (8 Dec, same thread)
- Nate chose Stack and Beside, with Stack the default, as a setting in Options > Interface > Shift bar. Ring was dropped.
  The setting is `shift_bar` (0 Stack, 1 Beside) in `orvale_core/src/settings.rs`.
- Verified: `cargo test` for orvale_core settings and terrane_app stack/item_title passes; captures options_interface,
  hud_shift_beside and hud_stack_all viewed. Not seen on GPU.
