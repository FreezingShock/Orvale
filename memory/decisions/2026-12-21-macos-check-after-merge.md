# app-macos stays an after-merge check

Status: Decided (21 Dec 2026, Nathan, decision card in the CI thread).

- `app-macos` is not required by the `main` ruleset and does not run on pull requests. It runs on pushes to `main`.
- The cost accepted: a Mac break can reach `main` and is found after the merge.
