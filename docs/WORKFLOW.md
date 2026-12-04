# How work happens on Orvale

Nathan runs a coordinator Claude and several worker threads at once. Each thread owns one part of the game or engine and
works on Nathan's PC or his MacBook. `CLAUDE.md` holds the rules. `docs/INDEX.md` says what to read for your area. This page
is the sequence every thread follows, from the first read to the hand-back.

## 1. Start

1. Read `CLAUDE.md`, `PITFALLS.md` (your area, and **Repo and parallel threads**), and the `docs/INDEX.md` row for your area.
   Find the decisions and sessions for it with `tools/memory_index.sh decisions <keyword>` and `... sessions <keyword>`.
2. Fetch and check the base. A stale `origin/main` hides merged work.
   ```sh
   git fetch origin main
   git log origin/main -1 --oneline
   ```
3. Check which open PRs own your files, before you edit anything:
   ```sh
   gh api "repos/FreezingShock/Orvale/pulls?state=open" --jq '.[] | "#\(.number) \(.title)"'
   ```
   Two threads never edit the same file. If an open PR owns a file you need, tell the coordinator and wait for its merge
   or a freeze window it names. Ask before you rebase someone else's branch.
4. Branch from `origin/main`: `git switch -c <part>-<short-name> origin/main`. On the PC, use a worktree (section 7).
   In a cloud session, use the branch the session names.

## 2. Build and test

Run what the change touches. CI runs the same commands on every PR.

| What changed | Run |
| --- | --- |
| Any Rust | `cargo fmt --all -- --check`. `cargo test --release -p terrane_core` (this includes the boundary guard, `tests/boundaries.rs`) |
| `terrane_core` (world, generation, meshing, LOD, saves) | The test above. For a change that must not change the world, compare the digests for seeds 7, 2026 and 1 before and after: `cargo run --release -p orvale --bin digest`. Equal lines mean the world did not change. A new biome also needs `gencache.rs` and the four places in PITFALLS |
| `crates/orvale` (rules, data, village, placement, palette) | `cargo test --release -p orvale` |
| Game or launcher code, or `terrane_app` | `cargo build --release -p orvale_game -p orvale_launcher --locked`. This is CI's command. It builds the game exe (`terrane_app.exe`) and the launcher. `cargo build -p terrane_app` builds only the library. Also `cargo test --release -p terrane_app` |
| Linux without ALSA | Add `--no-default-features` to the app build and test (PITFALLS, Build and run) |
| Anything the eye judges | Section 3 |
| Docs only | Nothing to build. CI skips the two app builds on a docs-only PR |

Keep clippy on the core clean: `cargo clippy --release -p terrane_core --all-targets`. `PITFALLS.md` records two warnings reported on 4 Dec, so check the count before you claim zero. Lint fixes go in their own PR.

Say what you ran. "Compiles on Linux, core tests pass" is a complete report. Do not write "works" for anything you did not
see running.

## 3. Screenshots: visual changes

- Every PR that changes how the game looks adds a capture preset for that look: a name in `presets()` in
  `crates/terrane_app/src/capture.rs`, with its position, yaw and pitch. Run the presets and look at the PNGs yourself
  before merge. Say in the PR what you saw.
- Capture mode draws the poses to PNG and exits. It hides the window and sends no keys, so it never takes focus from
  Nathan. Never send keystrokes or clicks to Nathan's PC.
  ```powershell
  $env:TERRANE_CAPTURE = 'preset:spawn,ring_water,far_view,shadow_close'
  .\target\release\terrane_app.exe 7
  ```
  Pictures go to `captures/`. `docs/REFERENCE.md` lists every preset, variable and script line.
- Headless captures run on a software renderer (Mesa lavapipe under Xvfb on Linux). They miss GPU-only bugs. The LOD
  crossfade (#142) broke the plaza views only on the PC and was reverted in #145. So a render change also needs the PC's
  capture run after merge, and the PR must say so.
- For timing, use `TERRANE_CAPTURE_HOLD` with `TERRANE_FRAME_LOG_SETTLED=1`, so the numbers start after loading. Compare
  captures against a baseline built from the same commit. An old binary once made a ribbon look new.
- Post the screenshots in the hand-back message (six at most per post), so Nathan sees them without digging.

## 4. Commit, push and open the PR

1. Write the session log and any decision log first (section 6), so the PR is complete when it opens.
2. Commit. The message says what changed and why. Do not name the model in commits or PR text.
3. Push: `git push -u origin <branch>`. Retry network errors up to four times with backoff.
4. Open the PR **ready for review, not as a draft**, and turn on squash auto-merge in the same step, while the checks are
   still running. The `main` ruleset requires `core-tests`, `app-windows` and `app-macos`, and requires the PR to contain
   the latest `main`. Auto-merge waits for all of that and does not merge before it passes. A PR that falls behind main
   is brought up to date by `update-open-prs.yml` (section 9), not by you, so do not merge `main` into your branch by hand
   unless the workflow's run failed for that PR.
   - On a machine where `gh` works: `gh pr create --fill`, then `gh pr merge <n> --auto --squash`.
   - In a cloud session, GitHub's GraphQL API is refused, so `gh pr create` and `gh pr merge` fail. Use REST:
     ```sh
     gh api repos/FreezingShock/Orvale/pulls -f title="<title>" -f head=<branch> -f base=main -f body="$(cat pr.md)"
     gh api -X PUT repos/FreezingShock/Orvale/pulls/<n>/ccr/auto_merge -f merge_method=squash
     ```
5. Check that auto-merge took. A PR that is already clean cannot take it, so a turn-on that fails means the PR needs a look:
   ```sh
   gh api repos/FreezingShock/Orvale/pulls/<n> --jq '{state, merged, auto_merge: (.auto_merge != null)}'
   ```
6. If a required check fails, fix it on the same branch and push. Do not disable or skip a test to get green.
7. Before you describe a PR as open or merged, check its number with the call above, or read `git log origin/main`. A
   coordinator note once listed #163 as merged while it was open.

Why not wait for green first: a draft left until it passes sits there until someone presses merge by hand, and GitHub
will not turn on auto-merge for a PR that is already clean.

CI detail: a docs-only PR (every file under `docs/`, `memory/`, `brand/`, or a top-level `*.md`) skips the two app builds, and
a skipped job counts as passing. Any other file builds everything. The rule lives in the `changes` job of `ci.yml`. Never put
`paths-ignore` on the whole workflow, or the required checks never report and auto-merge waits forever.

## 5. After merge

- GitHub deletes the head branch on merge. If a cloud session's branch delete is refused by the proxy, leave it and say so.
- A bug found after your PR merged: do not push to the merged branch, because the fix lands nowhere. Open a follow-up PR
  from a fresh `origin/main`.
- Hand back: message the coordinator with the PR link, one line on what to look at on which machine, and the screenshots.
  The PC then runs `update_and_run.bat`, which pulls `main`, builds and starts the game. Nathan says what he saw.
  Render changes need the PC run before anyone calls them checked.

## 6. Logs

Each PR adds its own files. Nothing shared is appended to.

- **Session:** `memory/sessions/<YYYY-MM-DD>-<slug>.md`, with the sections **Made**, **Verified** (and how), **Not verified**
  and **Next**. Keep it as short as the facts allow. Next is the list the next thread for this area reads.
- **Decision:** `memory/decisions/<YYYY-MM-DD>-<slug>.md`, with a title line and a `Status:` line: Decided, Temporary,
  Planned or Superseded. Change an old decision by writing a new file that supersedes it, and changing only the old file's
  status line.
- **Frozen, never edit:** `memory/DECISIONS.md`, `memory/SESSION_LOG.md`.
- **Consolidation:** session logs from before 4 Dec 2026 are in `memory/sessions/archive/`. Once a week or so, move the older
  top-level logs into `archive/` in a docs-only PR. Rename only, and fix the links to them. The `tools/memory_index.sh`
  listing covers both folders.

## 7. Machines and worktrees

| Machine | Folder | Rule |
| --- | --- | --- |
| Windows PC: i7-13700, RTX 3060 Ti, 16 GB | `C:\dev\Orvale` | The capture station's checkout. It stays on `main`. Run `update_and_run.bat` only here |
| Windows PC, a thread's work | `C:\dev\orvale-<slug>` | A worktree: `git worktree add C:\dev\orvale-<slug> -b <branch> origin/main`. Never switch the branch of `C:\dev\Orvale` |
| MacBook Air | `/Users/natea/Projects/Orvale` | Must also build. Use `./update_and_run.sh` (or `Orvale.command`) |

`update_and_run.bat` runs `git switch main` in whatever folder it is in, so do not run it inside a worktree. It skips the
build only when its build stamp equals `HEAD` and the launcher exe exists. `update_and_run.sh` has no stamp and always builds.

Threads cannot send keystrokes to the PC. Verification there is capture mode, or Nathan running the game.

## 8. Parallel threads

- One part per thread, with its own files. The shared files are where threads collide: `crates/terrane_app/src/app/mod.rs`,
  `render/mod.rs`, `worker.rs`, the `lib.rs` and `main.rs` files, `block.rs`, `menu/mod.rs`, every `Cargo.toml`, and the
  docs `PITFALLS.md`, `docs/REFERENCE.md` and `CLAUDE.md`. Keep a change to a shared file small and say so in the PR.
- A conflict in a `lib.rs`, `main.rs` or `mod.rs` list (`mod` and `pub use` lines) is the usual parallel-thread failure.
  Rebase on `origin/main`, keep both sets of lines, and rebuild before you push. Do not take one side silently.
- Add lines to `PITFALLS.md` in the section for your area, so two threads rarely touch the same lines. On a conflict,
  keep both.
- A PR that sits open for days goes stale. `update-open-prs.yml` keeps an auto-merge PR current with `main` after each merge,
  but it cannot resolve a conflict. A PR with a conflict is rebased by its thread, or the coordinator closes it. Do not leave a PR as a draft.

## 9. Up to date with main: why, and the one-time setup

**Why.** Two PRs can each pass CI on their own branch and still break `main` once both are merged. That happened on 4 Dec
2026 with #283 and #286, and #288 fixed it. Requiring each PR to contain the latest `main` closes the gap: the checks
then test the exact code that will land. Merge queue would do the same job, but GitHub offers it only for
organization-owned repositories, and this one belongs to a user account. So the repo uses the up-to-date rule instead.

**What runs.** `.github/workflows/update-open-prs.yml` runs after every push to `main`. For each open, non-draft PR with
auto-merge on, it merges `main` into the PR branch. The new head commit starts `core-tests`, `app-windows` and
`app-macos` again, and auto-merge lands the PR once they pass against the new `main`. A PR that conflicts with `main`
cannot be updated by the workflow. Its run then reports an error naming the PR, and that PR needs a rebase by its thread.

**Setup, once, by Nathan.** Do these in this order. Turning the rule on before the secret exists would leave every open
PR waiting with nothing to update it.

1. **Make the token.** GitHub → your profile picture → **Settings** → **Developer settings** → **Personal access tokens** →
   **Fine-grained tokens** → **Generate new token**.
   - Resource owner: `FreezingShock`. Repository access: **Only select repositories** → `FreezingShock/Orvale`.
   - Repository permissions: **Contents** → Read and write. **Pull requests** → Read and write. Leave the rest as is.
   - Expiration: a year is fine. Note the date. When it expires, the workflow fails with a clear error and this step repeats.
2. **Save the secret.** Repository → **Settings** → **Secrets and variables** → **Actions** → **New repository secret**.
   Name: `UPDATE_BRANCH_TOKEN`. Value: the token.
3. **Merge this PR, then run the workflow once.** After the PR lands, open **Actions** → **Update open PRs with main** →
   **Run workflow** → branch `main`. Every open auto-merge PR is updated. Check the log says each one was updated or was
   already current.
4. **Turn the rule on.** Repository → **Settings** → **Rules** → **Rulesets** → `main` → under **Require status checks to
   pass**, tick **Require branches to be up to date before merging** → **Save changes**. Do this only after step 3 is green.

If a PR is stuck after this, check the **Update open PRs with main** run for that PR number first.

## Branch strategy

One long-lived branch: `main`. Threads use short branches and merge by PR with auto-merge. `main` stays buildable because
the required checks gate every merge. An `integration` branch is not used. Revisit only if `main` breaks often despite CI.
