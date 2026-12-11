# Capture mode is focus-safe (6 Dec 2026)

## Made
- `crates/terrane_app/src/app/mod.rs`: capture ignores the saved fullscreen setting and never calls `set_fullscreen`.
  The window is created with `with_visible(false)` and `with_active(false)` in capture mode.
- `crates/terrane_app/src/app/input.rs`: `App::grab` returns early in capture mode, so no cursor grab, warp or hide.
- Docs: focus-safe rule and batching in `docs/workflow/screenshots-and-machines.md`; window rule in
  `docs/kb/app/window-loop-and-threads.md`; `docs/REFERENCE.md` capture row.

## Verified (and how)
- `cargo build --release -p terrane_app --locked` passes on Linux (winit 0.30.13 has `with_active`).
- Headless smoke run: `TERRANE_CAPTURE=preset:spawn TERRANE_CAPTURE_SIZE=640x360 xvfb-run -a terrane_app 7` wrote
  `captures/spawn.png`.

## Not verified
- Focus and cursor behaviour on Windows and Mac. Xvfb has no window manager, so focus stealing cannot be seen here.
  Needs a short PC check after merge, and only after asking Nate.
- Windows and Mac builds (CI runs them).

## Next
- Confirm on the PC that capture runs no longer move the cursor or take focus.
- Batch the PC capture presets into one launch per run.
