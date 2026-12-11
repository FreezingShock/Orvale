# Launcher and updater audit, stale-build lock and interrupted-build fallback (7 Dec 2026)

## Made
- `process::update` and `process::check`: a failed game build after `git pull` now locks Play (`Status::NeedsBuild`). Before, the
  pull moved HEAD to origin/main, the check then said "up to date", and Play ran the old exe.
- `orvale_core::update`: `NeedsBuild`, `build_failed_for`, file names `built_head.txt` and `build_failed.txt`. Unit test added.
- `update_and_run.bat`: restores parked `*.old` exes before anything is deleted; deletes `.old` only after a good build; records
  a failed build in `target/build_failed.txt`.
- `update_and_run.sh`: writes `target/built_head.txt` on success (it did not before), records failures, clears the building marker
  on INT, TERM and HUP.
- `docs/kb/tooling/launcher.md`: two invariants added.

## Verified (and how)
- `cargo fmt --all`, `tools/quiet.sh test-launcher cargo test --release -p orvale_core -p orvale_launcher --locked`: 442 core tests and
  the launcher tests pass; the launcher compiles on Linux.
- `scripts/update_and_run.sh` against a throwaway repo with a fake `cargo` (ok, fail, hang): a failed build writes the failure file
  and exits 1; a good build writes the built stamp and clears the failure; SIGTERM during a build removes the marker once the
  child exits.

## Not verified
- The Windows `.bat` changes: not run. Needs a PC run of `scripts/update_and_run.bat` in a worktree-safe way.
- The `NeedsBuild` lock in the GUI: the status line and the Update button have not been seen on screen.
- Timings: no update or launch benchmark was taken. The cloud box has 4 cores and cannot stand in for the PC (24 threads) or the Mac.
- Progress bar UI: not started.
- Clippy on the launcher: not run.

## Next
- Ask the coordinator for a PC slot: time `scripts/update_and_run.bat` (update and launch, with core count and whether build was
  skipped) and a mid-build close.
- Known gap: the Mac marker is ignored for 20 minutes after a hard kill (kill -9), and a second double-click then only raises a
  window that is not there. Fix: check the marker's PID is alive.
- Memory slider, worker threads and the 960x640 minimum were read, not stress-tested.
- Progress bar UI (glass style 1, gold accents, `crates/terrane_ui/src/motion.rs`) is a separate PR.
