# Chat and command box (3 Dec 2026)

## Made
- Mockups: three layouts on one design canvas (A Hearth Log, B Ledger Panel, C Command Rail) plus a pick board.
  Nate picked A. Link lives in the project thread, not in the repo.
- `terrane_core::command`: command table types, `parse`, `suggest`, `usage`, typed errors with the chat text.
- `terrane_core::chat`: `Log` (100 lines), `alpha` (fade in 0.2 s, hold 8 s, fade out 1 s), `Typing` (line,
  history, selection, Tab accept).
- `orvale::commands`: /gamemode (modes creative, survival, adventure; calls `set_mode`), /tp x y z, /seed [n],
  /help [command]. Mode-change lines from `take_mode_events` also cover the G switcher.
- `terrane_app`: chat drawing, key handling (T, /, typing, Tab, arrows, Backspace, Enter, Esc), commands run against
  the player and the seed. Hooks: window key handling, frame order (chat drawn when the menus are closed), clicks
  ignored while the box is open, capture presets `chat_lines` and `chat_box`.
- Decision: memory/decisions/2026/2026-12-03-chat-command-box.md

## Verified
- `cargo test --release -p terrane_core --lib`: 85 passed (new tests cover parsing, suggestions, errors, fades,
  history, selection, control characters).
- `cargo test --release -p orvale --lib`: 93 passed (new tests cover each command's action and its error text).
- `cargo check` and `cargo build --release -p terrane_app` pass on Linux.
- `cargo clippy --release -p terrane_core --all-targets`: one warning in `anim.rs` (assert_eq with a literal bool,
  existing code, not touched here). Library code has no warnings.
- Capture run under xvfb-run (libxkbcommon-x11-0 installed): `preset:chat_box` and `preset:chat_lines` wrote PNGs.
  Looked at both: the box, the suggestion list, the highlighted row, autofill, the Tab badge, the error edge, and
  the fade of the oldest line are all as designed.

## Not verified
- Not run on the PC (Windows GPU) or on a Mac. Not seen with real key presses: only the capture presets were drawn.
- Keyboard: text comes from winit's key text, so IME input (some Asian and dead-key layouts) is not handled.
- /tp into solid ground: the body is placed as given, not checked for ground. Not tested in play.
- /gamemode and the mode-change lines: unit-tested for parsing only. Not played with real keys.

## Next
- Rebased onto main with game modes (#111) and flight (#112); the capture presets were run again after the rebase.
- Hotbar and inventory: the chat sits above the hotbar line; that thread decides the exact spacing.
- /give when the inventory lands.
- A PC capture of `chat_box` and `chat_lines` before merging the look is final.
