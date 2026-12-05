# PRs must contain the latest main before they merge

Status: Decided (4 Dec 2026, thread "Stop PR clashes from breaking main")

Two PRs that each pass CI on their own branch can break `main` once both are merged. #283 and #286 did this, and
#288 fixed it. Each PR must now contain the latest `main`, so the checks test the code that will actually land.

**Decision:** turn on the ruleset option "Require branches to be up to date before merging" for `main`. Add
`.github/workflows/update-open-prs.yml`, which after every push to `main` merges `main` into each open, non-draft
auto-merge PR. It needs the secret `UPDATE_BRANCH_TOKEN`, a fine-grained personal token, because a push from the
default `GITHUB_TOKEN` does not start new checks.

**Not chosen: merge queue.** GitHub offers it only for organization-owned repositories (checked against GitHub's
"Managing a merge queue" docs, 4 Dec 2026). This repo is owned by a user account.

**Supersedes:** the "merge queue is not on" and "branches up to date is off" parts of `docs/GITHUB_SETUP.md`, written
30 Nov 2026. That setup chose to leave the rule off so PRs did not wait on manual updates. The workflow above removes
that manual step, so the trade-off no longer holds.

**Applies to:** every thread. `docs/WORKFLOW.md` (sections 4, 8 and 9) and `PITFALLS.md` say what to do. Nathan turns
the ruleset option on last, after the secret exists and the workflow has run once.
