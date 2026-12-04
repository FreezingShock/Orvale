# 2026-12-03 Toast stack (notifications)

## What changed
- `terrane_core::toast`: a stack of up to 3 visible toasts (6 alive). Enter 0.22 s, hold 3 s, leave 0.30 s,
  the oldest pushed out in 0.12 s, and a glide that closes the gap. No graphics, no game names. 11 tests.
- `orvale::notice`: the four kinds (Announcement, LevelUp, Milestone, ModeChange) with their tags and tones.
- `App::notify(kind, text, detail)` in `app/notify.rs`: shows a toast, and a detail goes to the chat as a system
  line. Not called by the game yet, so it is marked `#[allow(dead_code)]`.
- `crate::toast` draws the stack in the mode toast's look (plate style). It runs in the chat's egui pass, because a
  second `ui.run` in one frame panics.
- Capture presets `toast_stack` and `toast_burst`. The newest in `toast_stack` is settled, not still entering.
- `docs/game/TOASTS.md` is the API note. `docs/game/PLATE_STYLE.md` has a Toasts pointer.
- Merged main (#130 switcher glass, #131 title) into the branch. The only conflict was the `liquid` module line.

## Verified
- `cargo test --release -p terrane_core --lib`: 113 pass.
- `cargo test --release -p orvale --lib`: 106 pass.
- `cargo build --release -p terrane_app`: passes. The warnings left are in files this change does not touch.
- Captures under xvfb (`mode_toast`, `toast_stack`, `toast_burst`), viewed at 1:1 crop. Toast pitch is 54 px
  (46 px plate + 8 px gap), the same as the mode toast's spacing. `toast_stack` shows the three newest, and
  `toast_burst` shows notices 10 to 12. Copies are in the project folder under chat-command-box.
- Brute tests in core: constant stream for a minute, a burst of 200 in one instant, staggered slots closing up.

## Not verified
- Live play: the animation has not been seen moving in the running game, and nothing has been played live.
- Windows and Mac rendering of the toasts.
- The bench number is headless only. Measure on the PC before calling it fine there.

## Known gaps
- The G switcher still draws its own mode toast (`Force::Toast` in `switcher.rs`). When the character thread
  calls `notify(ModeChange, ..)`, a mode change would show two toasts in the same spot. Move the switcher's toast
  onto this stack, or let the mode change call only one.
- Toasts expire while a menu is open, and are not drawn until it closes.
