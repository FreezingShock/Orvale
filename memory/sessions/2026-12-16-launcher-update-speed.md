# Launcher update speed (16 Dec 2026)

## Made
- Update skips the network when the launcher's own check fetched origin/main in the last 2 minutes (`git merge --ff-only origin/main`), else normal pull.
- Restart step is hidden from the progress card unless the launcher's own code changed (new `Event::NeedsRestart`); card is 3 rows for game-only updates.
- After an update the update log and notes refresh by re-running the check; no launcher restart.
- Download and build durations print as lines under the bar, so before/after can be read on the PC and Mac.

## Verified (and how)
- `cargo check -p orvale_launcher` passes on Linux.

## Not verified
- Not run or seen on Windows, Mac or a GPU; no timings measured yet. Card height with 3 rows not screenshotted.

## Next
- PC/Mac run: compare the new "Download took / Build took" lines. Further gains (atomic exe swap, pruning) need those numbers first.
