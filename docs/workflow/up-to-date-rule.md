# Up to date with main: why, what runs, setup

Summary is in `docs/WORKFLOW.md`, section 9. This file has the detail.

**Why.** Two PRs can each pass CI on their own branch and still break `main` once both are merged. That happened on 4 Dec
2026 with #283 and #286, and #288 fixed it. Requiring each PR to contain the latest `main` closes the gap: the checks
then test the exact code that will land. Merge queue would do the same job, but GitHub offers it only for
organization-owned repositories, and this one belongs to a user account.

**What runs.** The update workflow was removed on 9 Dec 2026, so nothing runs now. It used to run after every push to `main`. For each open, non-draft PR with
auto-merge on, it merges `main` into the PR branch. The new head commit starts `core-tests`, `app-windows` and
`app-macos` again, and auto-merge lands the PR once they pass against the new `main`. A PR that conflicts with `main`
cannot be updated by the workflow. Its run then reports an error naming the PR, and that PR needs a rebase by its thread.
If a PR opened just after a push to `main` shows "behind", dispatch the workflow by hand.

**Setup.** Once, by Nathan: the token, the secret and the ruleset. The steps are in `docs/workflow/update-rule-setup.md`.
