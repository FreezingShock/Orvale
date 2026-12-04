# Closing the game reopens the launcher

Status: Decided (4 Dec 2026, Nathan's ask in the launcher thread, as a feature).

**Decision:** When Play starts the game with "close launcher on play" on, the launcher closes and a waiter process
reopens the launcher once the game has exited.

**How it works:** `process::spawn_reopen` starts this program with `--reopen-after <game pid>`. That copy waits until
the game's process has ended (`process::wait_until_exited`), then continues as a normal launch. It takes the
single-instance lock only then. If another launcher is open by then, it raises that one and exits.

**How to apply:**
- Keep the waiter's lock behaviour. It must go through the normal claim, not skip it.
- The waiter clears `ORVALE_RELAUNCH`, so it can never hand over a lock during an update.
- If the waiter cannot start, the launcher stays open and says so. Nothing is left running with no launcher.
