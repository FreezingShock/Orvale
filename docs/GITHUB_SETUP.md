# GitHub setup for FreezingShock/Orvale

The repo is public. Changes land through pull requests that auto-merge (squash) into `main` once CI passes.

## What CI runs (`.github/workflows/ci.yml`)

| Check name | Runner | What it proves | Required |
| --- | --- | --- | --- |
| `core-tests` | Ubuntu | `cargo test --release -p terrane_core` passes, `terrane_core` still has no dependencies, the seed 7 world map still generates | Yes |
| `app-windows` | Windows | `terrane_app` release build compiles against the locked crates | Yes |
| `app-macos` | macOS | Same on the Mac, since both machines must build. Runs on `main` after the merge, not on PRs | No |
| `clippy` | Ubuntu | clippy on `terrane_core`, warnings fail | No, informational |
| `rustfmt` | Ubuntu | no newly unformatted files (`tools/fmt_new.sh`) | No, informational |
| `changes` | Ubuntu | Helper, not required. Lists the PR's changed files and sets whether the two app builds run | No |

CI compiles the app; it cannot run it (no GPU on the runners). Seeing it on screen is still Nathan's job.
No secrets are needed. The workflow token is read-only (`permissions: contents: read`).

### Docs-only pull requests

If every changed file is under `docs/`, `memory/` or `brand/`, or is a top-level `*.md`, the two app
builds are skipped. `core-tests` still runs. A skipped job counts as passing for a required
check, so auto-merge goes ahead. Any other change, a push to `main`, or a merge-queue run builds everything.
The rule lives in the `changes` job in `ci.yml`. Keep the allowlist tight: when in doubt, a path is code.

Do not put a `paths-ignore` on the whole workflow instead. Then the required checks never report on a docs
PR and auto-merge waits forever.

### Speed notes (measured 30 Nov 2026)

- Recent runs on `main` and PRs: about 55 to 80 seconds wall clock when the Rust cache is warm. A cold
  Windows cache (after a `Cargo.lock` change) took 140 to 180 seconds.
- Linux, 4 cores, cold: `cargo build -p terrane_app` (debug) 41 s, `--release` 74 s. A warm release
  rebuild of `terrane_app` after one source edit: 4 s. The debug build was not adopted: it saves time
  only on a cold cache, and it would stop CI building the same profile as `scripts/run.bat`.
- `terrane_core` tests, release, cold on Linux: 7 s including compile. Not worth changing.
- `cache-on-failure` is on, so a fix pushed after a red run reuses the dependencies it already built.
- Merge queue is not available. GitHub offers it only for organization-owned repositories, and this one is
  owned by a user account. Instead, PRs must contain the latest `main` before they merge ("Require branches
  to be up to date"). Decided 4 Dec 2026 after #283 and #286 each passed alone and broke `main` together.
  `.github/workflows/update-open-prs.yml` (which kept open auto-merge PRs current) was removed in #796.
  See `docs/workflow/update-rule-setup.md`, for the setup.

## Settings already on (set by Nathan, checked 30 Nov 2026)

- Allow auto-merge, automatically delete head branches.
- Pull requests: squash merge only (merge commits and rebase merging are off).
- Ruleset `main` (id 28364572): **active**. Targets the default branch. Blocks deletion and non-fast-forward
  pushes. Requires a pull request with 0 approvals, squash only. Requires status checks `core-tests`,
  `app-windows` (source: GitHub Actions). "Require branches up to date" is **on** (set by Nathan
  on 5 Dec 2026, after the token, secret and workflow run in `docs/workflow/update-rule-setup.md`). The update workflow
  keeps open auto-merge PRs current with `main`.
- Threads can enable auto-merge straight after opening a PR. It merges once the required checks pass and the
  PR contains the latest `main`. It does not merge before then, so a red PR stays open.

## Settings Nathan sets by hand

Repository → **Settings** (needs the owner account):

1. **Rules → Rulesets → New ruleset → New branch ruleset**
   - Ruleset name: `main`. Enforcement status: **Active**.
   - Bypass list: leave empty (or add *Repository admin* with "For pull requests only" if you want an emergency override).
   - Target branches: **Add target → Include default branch**.
   - Tick **Restrict deletions** and **Block force pushes**.
   - Tick **Require a pull request before merging**. Required approvals: **0** (you work alone; with 1 you could never approve your own PRs and auto-merge would stall). Allowed merge methods: **Squash**.
   - Tick **Require status checks to pass**. Click **Add checks** and add exactly `core-tests`, `app-windows`. Tick "Require branches to be up to date before merging" too, but only after the setup in `docs/workflow/update-rule-setup.md` (the `UPDATE_BRANCH_TOKEN` secret and the update workflow). Without them, PRs that fall behind wait with nothing to update them.
   - Do not add `clippy` or `rustfmt` as required yet.
   - **Create**.
2. **General → Pull Requests**: untick *Allow merge commits* and *Allow rebase merging* so only squash remains (matches the ruleset). Tick *Always suggest updating pull request branches*.
3. **Actions → General**
   - Actions permissions: *Allow all actions and reusable workflows* is fine. Stricter option: *Allow FreezingShock, and select non-FreezingShock, actions*, tick *Allow actions created by GitHub*, and list `dtolnay/rust-toolchain@*, Swatinem/rust-cache@*`.
   - Approval for running fork pull request workflows: **Require approval for all external contributors**.
   - Workflow permissions: **Read repository contents and packages permissions**. Leave *Allow GitHub Actions to create and approve pull requests* off; nothing here needs it. Turn both on only if a future workflow has to open PRs itself.
4. **Advanced Security** (called *Code security* on some accounts): turn on **Dependabot alerts**, **Dependabot security updates**, **Secret scanning** and **Push protection**. All free on public repos.
5. **Secrets and variables → Actions**: add `UPDATE_BRANCH_TOKEN`, a fine-grained token for this repo (Contents and Pull requests: read and write). Steps in `docs/workflow/update-rule-setup.md`.

## Day to day

    git fetch origin main
    git switch -c <short-branch-name> origin/main
    # change, commit
    git push -u origin <short-branch-name>
    gh pr create --fill
    gh pr merge <n> --auto --squash
    gh api repos/FreezingShock/Orvale/pulls/<n> --jq '{state, merged, auto_merge: (.auto_merge != null)}'

After the merge GitHub deletes the branch. `git switch main && git pull` brings the local checkout back in line.

Cloud sessions cannot use the GraphQL API that `gh pr create` and `gh pr merge` need. There, use the REST routes in
`docs/WORKFLOW.md`, section 4: `gh api repos/FreezingShock/Orvale/pulls ...` to open the PR, and
`gh api -X PUT repos/FreezingShock/Orvale/pulls/<n>/ccr/auto_merge -f merge_method=squash` to turn auto-merge on.
The last command above shows whether the PR is merged and whether auto-merge is on.

## Memory log conflicts

The old shared logs, `memory/archive/SESSION_LOG.md` and `memory/archive/DECISIONS.md`, were append-only and edited by every
thread, so they were the usual cause of a PR going "dirty". They are now frozen history. Each session gets its
own file in `memory/sessions/`, and each decision its own file in `memory/decisions/`. Nothing shared is
appended to, so nothing conflicts. `.gitattributes` still sets `merge=union` on the old logs. That helped local
merges only: PRs #16, #17 and #22 still went dirty on github.com, which is why the switch was made.
