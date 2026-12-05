# 2026-12-04: one launcher at a time, tagline removed, sharp buttons, branch name in the status line

Thread: "Make the launcher resizable" (follow-up asks from Nathan, relayed by the coordinator).

## Made
- `crates/orvale_launcher/src/single.rs` (new): single-instance lock on `launcher.lock` in the config folder, using
  `File::try_lock` (the OS lock, released when the process ends). A second launch writes `launcher.raise`; a thread
  in the running launcher removes it and sends `Minimized(false)` and `Focus`. A launch with `ORVALE_RELAUNCH` set
  (the post-update restart) waits up to 10 s for the lock.
- `crates/orvale_launcher/src/main.rs`: `main` claims the lock first; `Taken` exits with status 0. The tagline is
  removed from the left column, and the worlds card's room constants moved to match (tight 408, full 448).
- `crates/orvale_launcher/src/ui.rs`: `link_button`, a sharp button with cut corners. On hover its rule turns gold,
  an arrow slides in from the right, and the label turns gold when asked. Used by "How to play" (gold label) and
  "All updates" (keeps its label colour, since gold on green is hard to read).
- The status line sets the branch name, `origin/main`, in the ember accent (`status_job`). Its text is now cream, so
  the accent shows; the attention icon stays ember.
- `memory/decisions/2026/2026-12-04-single-launcher.md`.

## Verified
- Linux, Xvfb: a second launch exits in about 12 ms with status 0, and the first window stays up; the raise file is
  removed by the running launcher. A relaunch with the first running waits 10 s and exits. A relaunch that starts
  while the first is closing takes over and keeps running.
- Hover capture of "How to play" at 960 by 640: gold label and rule, arrow on the right.
- `cargo fmt --check`, `cargo test -p orvale`, `cargo test -p terrane_core --test boundaries`: pass.

## Not verified
- Windows and macOS: the lock (`LockFileEx`/`flock` through `try_lock`) is expected to work, but not run. The focus
  request may not raise a window on Windows when another app has focus; the taskbar may only flash.
- The Windows relaunch goes through `Orvale.vbs` and `scripts/update_and_run.bat`. The .bat was changed later (see below); the
  PC thread should confirm the relaunch still reaches the new launcher after the lock is released.
- The minimised case of raise is not tested (no window manager in Xvfb).

## Next
- The PC thread to run an update end to end once, and check that the restarted launcher opens.

## Later: the old window stays open until the new one is up
- `finish_confirmation` clears the `launcher.up` marker, drops the lock (`single::release`), and starts the restart
  script (`process::relaunch`, which now returns the child). The old window stays open with "Updating…" in the status
  block and on the Play slot. The new launcher writes `launcher.up` once its window exists (`single::mark_up`, called
  in the eframe creation closure). `check_handover` sees the marker and closes the old window.
- Failure: if the script ends and no marker appears within `HANDOVER_GRACE` (15 s), or `HANDOVER_TIMEOUT` (20 min)
  passes, the old window takes the lock back (`single::reclaim`) and shows the error. If another launcher holds the
  lock by then, the old window closes, since that launcher is up.
- The raise watcher acts only while the process holds the lock (`HOLDING`), so a closing window does not take a raise
  request meant for the new launcher.
- `scripts/update_and_run.bat` and `scripts/update_and_run.sh` no longer wait before rebuilding (`ping -n 4` and `sleep 3` removed).
  The rename-aside (#195) and the exit-3 fallback are unchanged. The running exe is renamed aside, which Windows allows,
  as before.
- Caveat: while the restart runs, the lock is free, so a second double-click of Orvale starts a second build. The
  window is open the whole time, but the lock is not held. Closing that gap would need a separate build lock.

## Verified (Linux, Xvfb, debug build)
- After start, `launcher.up` exists in the config folder. A second launch exits with status 0, and the raise file is
  consumed.
- Capture of the caption plate at 960 by 700: square corners and the inner rule line, with the ember tab kept.
- `cargo build`, `cargo clippy -p orvale_launcher` (no warnings in the launcher), `cargo test -p orvale` and
  `cargo test -p terrane_core --test boundaries`: pass.

## Not verified
- A real update end to end, on Windows and on Mac. The sandbox cannot run the rebuild, so the handover's close, its
  error path and the exit-3 fallback have not been seen running. The PC must run one real update after merge.
- Windows and macOS builds of the launcher. Linux only.
- A "Updating…" screenshot: the state is only reached after a real update.
