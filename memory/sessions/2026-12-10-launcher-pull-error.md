# Launcher "main has diverged" alert (10 Dec 2026)

## Made
- `scripts/update_and_run.sh` now tells a failed download, a real divergence and any other pull failure apart. Each gets its own alert. The "diverged" text only appears when local main has commits GitHub lacks.

## Verified
- Read the reflog on Nate's Mac: local main equals origin/main at 6e2a5ff2 now, with no local-only commits. origin/main has only fast-forward updates. No code path in the launcher commits to main.
- Ran the new block in scratch repos (not Nate's checkout): unreachable origin, a local-only commit, an untracked file blocking the merge, and the happy path. Each gives the expected message or passes.
- `sh -n` on the whole script.

## Not verified
- The 8:49 AM failure itself. Its cause is not in the logs (build_log.txt is from 9 Dec). The likely cause is a failed download, since the old message reported every pull failure as divergence, but this is inferred.
- A full launcher run on Mac or Windows. The Rust launcher's update path (`process.rs`) is unchanged.

## Next
- If the alert appears again, its text now says which case it is.
