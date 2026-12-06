# Scripted input for headless runs (6 Dec 2026)

## Made
- `TERRANE_INPUT=<script>`: replays timed keys, mouse down and up, clicks, drags, scroll, look, chat open and
  close, `give`, shots and state checks inside the app. The window is hidden and inactive, the cursor is never
  touched, no OS input is sent, and no save is read or written.
- `crates/terrane_app/src/script_input.rs` (parser, runner, report; engine code, names no game).
- `crates/terrane_app/src/app/script.rs` (runs each step through the app's own handlers; the checks read
  pack, chat, menu, hotbar and bag count).
- `crates/terrane_ui/src/lib.rs`: `inject_pointer` and `inject_button`, so egui sees the pointer.
- Hooks: `frame.rs` (step each frame; shot on request), `mod.rs` (`headless()`, `give_material`, exit status),
  `input.rs` (virtual grab), `chat_keys.rs` (open_chat and close_chat made `pub(super)`), `capture.rs`
  (`write_png` made `pub(crate)`).
- Four example scripts in `docs/workflow/input-scripts/`, and `docs/workflow/scripted-input.md`.
- REFERENCE.md lists `TERRANE_INPUT` and `TERRANE_INPUT_OUT`; INDEX row and screenshots doc point to the new doc.

## Verified (and how)
- `cargo fmt --all -- --check`: clean.
- `cargo build --release -p orvale_game --locked`: passes on Linux (after installing libasound2-dev).
- `cargo test --release -p terrane_core` (includes the boundary guard): 180 passed.
- `cargo test --release -p terrane_app`: 189 passed, 4 ignored (7 of them are the new script_input tests).
- Clippy on terrane_app and terrane_ui: no warnings on the lines this change touches (39 existing warnings
  elsewhere, e.g. frame.rs:472, input.rs:225).
- The four example scripts run headlessly under xvfb-run (Mesa lavapipe). Checked by eye in the PNGs:
  - title hover: the UPDATES button shows its hover line in `hover_updates_a.png`.
  - item move: after the two clicks the five oak logs moved from hotbar slot 1 to bag slot 3 and the count
    stays 5 (`expect count orvale:oak_log 5` passes before and after).
  - chat then M: the expects pass (`chat open`, `chat closed`, `pack open`). The Pack's greyed look is not
    checked by eye yet (see Not verified).

## Not verified
- The launcher (`orvale_launcher`) is not covered. Its own egui loop does not run this harness.
- The "Pack greyed out after closing chat" bug: the script reproduces the path (chat, then M, pack open) and
  the PASS checks logic. Whether the Pack draws greyed is not confirmed from the PNG.
- The sprint-while-empty case has no automatic check (stamina is not exposed). The shots exist to read by eye.
- Nothing ran on the Windows PC or the Mac. GPU-only behaviour is not checked here.
- The inventory dupe bug itself: this run shows the count staying at 5 for one move path, not that the
  original hotbar-binding dupe is gone on `main`.

## Next
- Launcher harness: the same step list in `orvale_launcher`, so the Update button hover can be tested there.
- Expose stamina (and the hover target) to `expect`, so the sprint case is a check and not a look.
- Typing into the chat box (a `type` line), so chat commands can be tested.
- Run the four scripts on the PC in a worktree, one run at a time, after this merges.
