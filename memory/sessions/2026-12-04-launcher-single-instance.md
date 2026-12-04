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
- `memory/decisions/2026-12-04-single-launcher.md`.

## Verified
- Linux, Xvfb: a second launch exits in about 12 ms with status 0, and the first window stays up; the raise file is
  removed by the running launcher. A relaunch with the first running waits 10 s and exits. A relaunch that starts
  while the first is closing takes over and keeps running.
- Hover capture of "How to play" at 960 by 640: gold label and rule, arrow on the right.
- `cargo fmt --check`, `cargo test -p orvale`, `cargo test -p terrane_core --test boundaries`: pass.

## Not verified
- Windows and macOS: the lock (`LockFileEx`/`flock` through `try_lock`) is expected to work, but not run. The focus
  request may not raise a window on Windows when another app has focus; the taskbar may only flash.
- The Windows relaunch goes through `Orvale.vbs` and `update_and_run.bat`. The .bat is the PC thread's file and was
  not changed; the PC thread should confirm the relaunch still reaches the new launcher after the lock is released.
- The minimised case of raise is not tested (no window manager in Xvfb).

## Next
- The PC thread to run an update end to end once, and check that the restarted launcher opens.

## Later: the restart hands the lock over at once
- `finish_confirmation` drops the single-instance lock right before `process::relaunch` spawns the new launcher, then
  closes the window. If the spawn fails, the lock is taken back (`single::reclaim`) and the window stays open.
- Not verified end to end: the update path needs a rebuild, which the sandbox cannot run. Checked only that the lock
  is free after the drop and that a second launch exits (Linux).
- The gap is not all in the launcher. `update_and_run.bat` (PC thread's file) waits `ping -n 4` when
  `ORVALE_RELAUNCH` is set, then runs `cargo build`. `update_and_run.sh` sleeps 3 s. So the new window appears only
  after that build, which takes minutes after a code change. Removing the visible gap needs the old window to stay
  until the new one is up. That is a handoff via a marker file, and needs the PC thread's agreement.
- Crash or failed rebuild: `update_and_run.bat` restores the previous exe and starts it (exit code 3), so a launcher
  still opens. If the whole restart chain fails, nothing reopens and the old window has already closed. That
  fallback lives in the .bat and the sh script, not in this crate.
