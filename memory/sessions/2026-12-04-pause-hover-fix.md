# 2026-12-04: pause menu stale hover and muddy secondary faces (thread `claude/random-seed`)

## Made
- Stale hover: `terrane_ui/src/lib.rs` gets `Ui::forget_pointer()`, which pushes `egui::Event::PointerGone`.
  `app/input.rs` `grab(false)` calls it when the cursor is released. While grabbed, the cursor is hidden and egui keeps
  the last position it saw. After release, that spot can sit over the middle button of a centred menu (Options).
  Nothing shows hovered until the pointer moves again.
- Secondary faces: `menu/widgets.rs` `face_gradient` takes `primary`. A secondary button's warm tint starts at 0.10
  (was 0.22) and reaches 0.32 on hover (was 0.50). The primary Resume face is unchanged.

## Verified
- `cargo build -p terrane_app` clean. `cargo test -p terrane_app -p terrane_ui`: 101 passed, 2 ignored.
  `cargo test -p terrane_core --test boundaries` passes. `cargo fmt --all` clean.
- Headless capture `preset:pause_menu` (Xvfb :96): Options is in its rest state, and the secondary faces are greyer.
  Picture: `captures/pause_menu.png` (git-ignored).

## Not verified
- The stale-hover fix is not reproduced. Headless captures have no real pointer, so Options was never hovered there.
  The fix needs a check on the PC: play, click to capture the mouse, press Esc with the pointer on the centre of the
  screen, and confirm Options is not hovered until the mouse moves.
- The secondary tint is judged from one headless frame on the blurred background, not on the PC GPU.
- Windows and macOS: CI only.

## Next
- Title loads only chunks near the cairn; measure load time before and after.
