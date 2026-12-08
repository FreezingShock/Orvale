# Open PRs ready for review, with squash auto-merge on in the same step

Status: Decided

**Decided** (4 Dec 2026, thread "Update repo docs and knowledge", at Nathan's standing rule for merges).

A pull request opens ready for review, not as a draft, and `gh pr merge --auto --squash` (or the REST `ccr/auto_merge`
route in a cloud session) is turned on straight away, while the checks are still running. Auto-merge then waits for
`core-tests`, `app-windows` and `app-macos`, and merges by itself when they pass.

**Why:** a draft left until it turns green stays open, and GitHub refuses auto-merge once a PR is already clean, so
the PR needed Nathan to press merge by hand. Opening it ready with auto-merge on avoids both.

**Applies to:** every thread. Written into `CLAUDE.md` ("How changes land"), `docs/WORKFLOW.md` (step 5) and `PITFALLS.md`.
