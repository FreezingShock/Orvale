# update-open-prs: skip conflicting PRs (6 Dec 2026)

## Made
- `.github/workflows/update-open-prs.yml`: a merge conflict on one open auto-merge PR is now a warning for that PR
  and the loop goes on. Before, the first conflict set `failed=1` and the whole run went red.
- Other errors (missing secret, cannot list PRs, other update failures) still fail the run.

## Why
- The 21:01 UTC run failed on PR #394: "merge conflict between base and head" (HTTP 422). Its other open PRs were
  not updated in that run. The thread that owns #394 needs to rebase it.

## Verified (and how)
- YAML parses (`yaml.safe_load`). Logic read by hand. Not run against GitHub: the workflow only runs on push to main.

## Not verified
- The next push to main is the first real run of the new branch. Check its log for the `::warning::` line on #394.

## Next
- #394's thread rebases onto main. If another conflict appears, the run shows a warning and not a failure.
