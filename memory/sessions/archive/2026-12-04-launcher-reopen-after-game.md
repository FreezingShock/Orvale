# 2026-12-04: closing the game reopens the launcher

Nathan asked for this as a feature (launcher thread, coordinator relay). It was first reported as a bug, then
confirmed as intended.

## Made
- `crates/orvale_launcher/src/process.rs`: `spawn_reopen` (starts the launcher with `--reopen-after <pid>`),
  `reopen_after` (reads the argument), `wait_until_exited`, and `is_running` (`kill -0` on Mac and Linux,
  `tasklist` on Windows, both through `quiet`).
- `crates/orvale_launcher/src/main.rs`: `main` waits for the game first when started with `--reopen-after`. `play`
  now keeps the child's id, starts the waiter, then closes. If the waiter cannot start, the window stays open with
  the error.
- `memory/decisions/2026/2026-12-04-reopen-after-game.md`.

## Finding
- No code in the launcher, the game or the scripts reopened the launcher on game exit before this change. The
  reopen the coordinator saw has no source in this repo, so the change adds the feature rather than fixing a
  watchdog.

## Verified (Linux, Xvfb, debug build, fake game that sleeps 6 s)
- Play closes the launcher. A waiter process stays up with no window. When the game exits, the launcher window comes
  back in the same process, and no second launcher starts.
- `cargo fmt`, `cargo build -p orvale_launcher` (no launcher warnings), `cargo test -p terrane_core --test boundaries`.

## Not verified
- Windows: the `tasklist` check and the reopen. The launcher was not run on Windows.
- A manual launch while the game runs. By reading the code, the waiter should find the lock held, raise the open
  window and exit. A test run did not cover this case.
- Mac: the `kill -0` path was run on Linux only.
