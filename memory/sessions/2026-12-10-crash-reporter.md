# Plain-language crash reporter (10 Dec 2026)

## Made
- `orvale_core::crash_report`: classifies the recorded reason and exit status (out of memory, GPU lost, no graphics, egui texture, shader, disk full, save access, driver crash, killed, unknown) into a headline and likely fixes; builds the copyable log.
- Panic hook (`start_error`) now also keeps `crash_log.txt` (thread, place, backtrace) beside `last_error.txt`.
- Launcher `crash.rs`: a modal card with headline, reason, fixes, Copy log, Open log folder, Close and the full log. Shown for a leftover `last_error.txt` at start and for a non-zero game exit (exit status used when no reason was recorded). Replaces the old one-line error for crashes.

## Verified
- `cargo test -p orvale_core` (682 pass, incl. 5 new crash_report tests and the hook test), `terrane_core` tests, fmt, launcher release build on Linux.
- Launcher run under Xvfb with a seeded `last_error.txt`: card looks right (/mnt/project-files/crash-reporter/crash_card_oom.png).

## Not verified
- Windows and Mac builds (CI), a real game crash end to end, the Copy and Open folder buttons (clipboard and file manager are not available headless).
- wgpu device-lost and OOM reach the hook only if wgpu 30's default handler panics; not checked on a GPU.

## Next
- Trigger a real crash on the PC (e.g. a debug env that panics) and check the card. Consider a wgpu uncaptured-error handler that writes the reason before exit if the default does not panic.
