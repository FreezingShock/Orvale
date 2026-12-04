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
- The Windows `update_and_run.bat` is owned by the PC thread. This decision does not change it.
