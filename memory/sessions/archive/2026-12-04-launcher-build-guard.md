# 2026-12-04: the restart keeps the lock through the rebuild, and a second double-click cannot start a second build

Follow-up to #232 (the old window stays open until the new one is up). The coordinator asked for the gap to be closed
in a separate PR, with the .vbs guard and a 20-minute stale timeout.

## Made
- Restart hand-over changed. The old window keeps the single-instance lock through the whole rebuild. A launch during
  the rebuild raises the "Updating…" window and starts nothing. The new launcher writes `launcher.ready` before it
  takes the lock (`single::claim`, in relaunch mode). The old window sees the marker, releases the lock
  (`single::release`), and closes. Only then can the new one take the lock. Before, the old window let go at once
  and the new one could start a second copy during the rebuild.
- Failure: if the restart script ends with no ready marker after `HANDOVER_GRACE` (15 s), or `HANDOVER_TIMEOUT`
  (20 min) passes, the old window keeps the lock, stays open, and shows the error. It no longer takes the lock back,
  because it never let go. `single::reclaim` is removed.
- `crates/orvale_launcher/src/single.rs`: `READY` marker, `mark_ready`, `clear_ready`, `is_ready`. `mark_up`,
  `clear_up`, `is_up`, `reclaim` removed. `claim` writes the ready marker when `ORVALE_RELAUNCH` is set.
- `crates/orvale_launcher/src/main.rs`: `finish_confirmation` clears the ready marker and starts the script; it no
  longer touches the lock. `check_handover` releases the lock and closes on ready. `mark_up` removed from the eframe
  creation closure.
- `Orvale.vbs` (Windows): before it runs the update, it checks `launcher.building` in the Orvale folder. If the marker
  is under 20 minutes old, it writes `launcher.raise` to `%APPDATA%\Orvale` and exits. Otherwise it writes a fresh
  marker, runs `scripts/update_and_run.bat`, and deletes the marker. A marker older than 20 minutes is ignored and replaced.
- `scripts/update_and_run.sh` (Mac and Linux): the same guard, using the same marker in the Orvale folder and the
  config folder for the raise request (`~/Library/Application Support/Orvale` on Mac, `$XDG_CONFIG_HOME/orvale` or
  `~/.config/orvale` elsewhere). The script removes the marker on exit with a trap, so every path clears it.
- `scripts/update_and_run.bat` is unchanged. The guard sits in the .vbs, which every Windows start goes through, including
  the relaunch.

## Verified
- Linux, shell guard, in a scratch copy: a recent marker prints "already updating", writes the raise request and exits
  0 without touching git. A stale marker (30 minutes old) and no marker both continue, and the marker is gone after
  the run. Both continuing cases stop at `git switch main` in the copy (no repo), which is the expected failure.
- Linux, Xvfb, launcher: a launch with `ORVALE_RELAUNCH` set while another launcher holds the lock writes
  `launcher.ready`, waits 10 s, and exits without taking over. The running launcher stays up.
- `cargo fmt --check`, `cargo build -p orvale_launcher` (no warnings in the launcher), `cargo test -p terrane_core
  --test boundaries`.

## Not verified
- `Orvale.vbs`: no Windows here, so the VBScript has not been run. It was checked by reading only. The PC must check
  that a double-click during a build raises the window and does not build twice, and that the marker is gone after
  the build.
- The hand-over itself: the close on ready, the error path, and the exit-3 fallback have not been seen running, because
  a real update cannot run in the sandbox. The PC must run one real update end to end.
- Mac: the shell guard was run only on Linux.
- What a double-click does when no launcher is open during a build: it writes the raise request, which the next
  launcher consumes, so no window or message appears at once. Left as is.
