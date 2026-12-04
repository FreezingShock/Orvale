# 2026-12-04: Mac updater rebuilds the game when it is stale (thread `claude/project-thread-1h02v3`)

## Made
- `update_and_run.sh`: skips the build when the last successful build was of this HEAD, the programs exist, and no source
  under `crates/` (or the workspace `Cargo.toml` / `Cargo.lock`) is newer than the game. Writes `target/built_head.txt`
  after a good build, like the Windows `.bat`.
- After a build, checks the launcher and the game both exist, and refuses to start a game older than the sources.
- If a build fails and the previous launcher and game are still there, starts them, shows a dialog, and exits 3
  (the `.bat` does the same).
- `update_and_run.command`: exit 3 reads as "started the previous version", not "did not start".

## Diagnosis (MacBook Air, 4 Dec)
- Checkout was on `main` at `74b4908`, equal to `origin/main`, clean. The git side was fine.
- `target/release/terrane_app` (the game, built from `crates/orvale_game`) was dated 3 Dec 12:55, before #238 onward.
  The 4 Dec 08:37 build log has no `Compiling orvale_game` line, so the game was not relinked, and the launcher
  started the old game. The script only checked the launcher was there, not the game.
- A verbose `cargo build --release -p orvale_game` relinked the game at 08:42. Why cargo skipped it at 08:37 is not
  established.

## Verified
- `sh -n` on both scripts. Helper logic run against this checkout: no stale source when the game is new, a source
  reported when the game is old, skip when the stamp matches, rebuild when it does not.
- Not run end to end: the script switches to `main` and starts the launcher, so it was not run from this branch.

## Not verified
- The full script on a Mac, the fallback dialog, and the in-app Update button (`process.rs`), which still builds only
  `orvale_game` and has no stale check.

## Next
- Run `./update_and_run.sh` once on the MacBook after merge and check that `target/built_head.txt` is written.
