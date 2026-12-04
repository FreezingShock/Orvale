# Only one launcher runs at a time

Status: Decided (4 Dec 2026, Nathan's ask in the launcher thread).

**Decision:** The launcher holds an operating-system lock on `launcher.lock` in the config folder. A second launch
asks the first to show its window (a `launcher.raise` request file, watched on a thread) and exits.

**Why:** Two launchers at once would both check for updates and both could start an update. Nathan asked for one.

**How to apply:**
- The lock is the OS's, so a crash releases it. Do not add a stale-lock check on top.
- A relaunch after an update sets `ORVALE_RELAUNCH`, and waits up to 10 s for the lock, because the old launcher is
  still closing when the new one starts.
- Keep `process::relaunch` setting that variable. Removing it makes an update restart give up and close the window.
- The old window does not close when it starts the restart. It stays open ("Updating…") until the new launcher writes
  `launcher.up`, then closes. If the restart fails, it takes the lock back and shows the error. Do not close it
  right after the spawn again.
- `update_and_run.bat` and `update_and_run.sh` must not wait for the old window to close (the marker does that job).
  The rename-aside and the exit-3 fallback in the .bat stay as they are.
