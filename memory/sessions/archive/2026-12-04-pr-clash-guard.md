# Session: stop PR clashes from breaking main (4 Dec 2026)

## Made
- `.github/workflows/update-open-prs.yml`: after each push to `main`, merges `main` into every open, non-draft PR
  with auto-merge on, using `UPDATE_BRANCH_TOKEN`. Has a `workflow_dispatch` trigger for a manual run.
- `docs/WORKFLOW.md`: section 4 (step 4 names the up-to-date rule), section 8 (stale PRs), new section 9 (why, what
  runs, and Nathan's one-time setup in order: token, secret, manual run, then turn on the ruleset option).
- `docs/GITHUB_SETUP.md`: merge-queue paragraph, ruleset line, ruleset step and secrets step now match the new rule.
  The ruleset line still says the up-to-date option is **off** until Nathan turns it on.
- `PITFALLS.md`: one bullet in "Repo and parallel threads" about green PRs breaking `main` together.
- `memory/decisions/2026/2026-12-04-pr-current-with-main.md`: decision, and why merge queue was not chosen.

## Verified (and how)
- Checked the cause from the git log: #283 and #286 merged as separate commits and #288 fixed `main`.
- Confirmed the ruleset (id 28364572) has no merge-queue rule, and that `strict_required_status_checks_policy` is
  `false`, so PRs can merge without containing the latest `main`.
- Confirmed merge queue is limited to organization-owned repos. Read GitHub's "Managing a merge queue" page. The repo
  owner type is `User` (from `gh api repos/FreezingShock/Orvale`).
- Parsed the new workflow with PyYAML (keys and `push: branches: [main]` present) and syntax-checked its shell script with `bash -n`.
- First live run (5 Dec 2026 01:03 UTC, manual `workflow_dispatch` on `main`, run 47458763955): the token authenticated.
  #284 and #274 were updated and their checks restarted. #285 was already current, and GitHub replied 422
  "There are no new commits on the base branch." The first version matched only "up to date", so it reported an error
  and failed the run. A follow-up fix adds "no new commits" to the match.

## Not verified
- The workflow has not run on GitHub. The `update-branch` call and its "already up to date" and "expected head sha"
  error texts are from memory of the REST API, not tested against a live PR. The first run will show whether the
  grep matches.
- The `UPDATE_BRANCH_TOKEN` secret does not exist yet, so the first run on `main` will fail with the missing-secret
  error. This is expected until Nathan adds it.
- The ruleset option is not turned on. Nothing has changed on GitHub's side. No repo settings were changed from here.
- No Rust was changed. The app builds run on this PR because the workflow file is not under `docs/`. Nothing was run locally.

## Next
- Nathan: add the token and secret (WORKFLOW section 9, steps 1 and 2). Merge this PR. Run the workflow manually
  (step 3). Check the log. Then turn on "Require branches to be up to date" (step 4), and update the ruleset line in
  `docs/GITHUB_SETUP.md` to say it is on.
- If the manual run errors on a PR, check that PR's branch for conflicts with `main` and rebase it.
- If the token expires, the workflow fails with an authentication error from `gh api`, not the missing-secret error.
  Make a new token and save it under the same name.

## Later on 5 Dec 2026 (the same thread)
- Nathan made the token and secret, then ran the workflow. The first live run found the "no new commits" bug, and
  #323 fixed it (merged as `c75a0b9`). The "Not verified" items above are now checked: the match text is confirmed,
  and the token works.
- Nathan turned on "Require branches to be up to date" for `main`. The API reads `strict_required_status_checks_policy: true`.
- Verified after the rule was on: #323 was updated when #324 and #331 merged, and its checks reran on each new head.
  It then merged. The `c75a0b9` push run succeeded and updated five other open PRs (#325, #334, #340, #341, #342).
- Not checked: whether the token expires, and when. Note its expiry date when it is made.
