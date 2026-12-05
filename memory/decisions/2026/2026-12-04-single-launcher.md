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
- The old window keeps the lock through the rebuild. A launch during a rebuild raises its "Updating…" window and
  starts nothing. The new launcher writes `launcher.ready` before it takes the lock. The old window releases the lock
  and closes on seeing it. Do not let go earlier, or a second copy can start during the rebuild.
- Every update entry point is guarded against a second build: `Orvale.vbs` on Windows and `scripts/update_and_run.sh` on Mac
  and Linux. Each sees the `launcher.building` marker in the Orvale folder and raises the open window instead of
  building. A marker older than 20 minutes is ignored. The guard lives in the script, not the lock, because a double-
  click runs the script and never reaches the launcher.
- `scripts/update_and_run.bat` must not wait for the old window to close (the ready marker does that job). The rename-aside
  and the exit-3 fallback in the .bat stay as they are.
