# How work happens on Orvale

Nathan runs a coordinator Claude and several worker threads at once. Each thread owns one lane (section 8) and works on
Nathan's PC or MacBook. `CLAUDE.md` holds the rules, `docs/INDEX.md` says what to read for your area. This page is the
sequence every thread follows. Detail is in `docs/workflow/`.

## 1. Start

1. Read `CLAUDE.md`, your row in `docs/INDEX.md`, and the `PITFALLS.md` sections it names. Check the order of work in
   `docs/game/PRIORITIES.md` (stability gate, then entities, then underground) before you pick a task.
2. Find decisions and sessions by keyword: `tools/memory_index.sh decisions <kw>` and `tools/memory_index.sh sessions <kw>`.
   Read the two or three that match.
3. `git fetch origin main` and `git log origin/main -1 --oneline`. A stale `origin/main` hides merged work.
4. Check open PRs that own your files: `gh api "repos/FreezingShock/Orvale/pulls?state=open" --jq '.[] | "#\(.number) \(.title)"'`.
   Two threads never edit the same file. Ask the coordinator before you touch a file an open PR owns.
5. Name your lane and the files you expect to change in your first message to the coordinator.
6. Branch from `origin/main`: `git switch -c <part>-<short-name> origin/main`. On the PC, use a worktree (section 7).

## 2. Build and test

On a fresh Linux container, run `sh tools/setup_linux.sh` first (ALSA, udev, X11, Vulkan and Xvfb packages).

| What changed | Run |
| --- | --- |
| Any Rust | `cargo fmt --all -- --check`; `cargo test --release -p terrane_core` (includes the boundary guard) |
| `terrane_core` generation, meshing, LOD, saves | The test above. A change that must not change the world: compare digests for seeds 7, 2026, 1 with `cargo run --release -p orvale_core --bin digest` |
| `orvale_core` | `cargo test --release -p orvale_core` |
| Game, launcher or `terrane_app` | `cargo build --release -p orvale_game -p orvale_launcher --locked` (CI's command), and `cargo test --release -p terrane_app` |
| Linux without ALSA | Add `--no-default-features` (`docs/pitfalls/build-and-run.md`) |
| Anything the eye judges | Section 3 |
| Docs only | Nothing to build. CI skips the two app builds |

Run builds through `tools/quiet.sh <label> <cmd>`: one line when it passes, the error lines and log tail when it fails.
Say what you ran. "Compiles on Linux, core tests pass" is a complete report. Do not write "works" for anything you did not
see running. Timings and the fast loop: `docs/workflow/read-cheaply.md`.

## 3. Screenshots: visual changes

A visual PR adds a capture preset, runs it, looks at the PNGs and says what it saw in the PR. Presets and timing:
`docs/workflow/screenshots-and-machines.md`. Headless captures miss GPU-only bugs, so a render change also needs the PC
run after merge. Never write "unchecked on GPU". Use "GPU check pending" until the report exists, then "GPU check: pass"
or "GPU check: differs on <shot>". Give the report path or the pictures. Post at most six screenshots per post.

## 4. Commit, push and open the PR

1. Write the session log and any decision file first (section 6), so the PR is complete when it opens.
2. If a player would notice the change, add a `## Player notes` section to the PR body: one `- ` bullet per change, in plain words
   ("Doors open faster."). The launcher's update feed shows those lines; without them it tidies the PR title.
   Commit with a message that says what changed and why. Check `git status` for secrets and captures.
3. `git push -u origin <branch>`. Retry network errors up to four times with backoff.
4. Open the PR **ready for review, not as a draft**, and turn on squash auto-merge in the same step. Required checks:
   `core-tests`, `app-windows`, `app-macos`. The up-to-date rule is off, so a PR may merge on checks run against an earlier
   `main`; `main` runs the same checks on every push. Do not merge `main` in by hand unless a PR needs it (section 9).
   - Where `gh` works: `gh pr create --fill`, then `gh pr merge <n> --auto --squash`.
   - Cloud sessions (GraphQL is refused, so use REST):
     ```sh
     gh api repos/FreezingShock/Orvale/pulls -f title="<title>" -f head=<branch> -f base=main -f body="$(cat pr.md)"
     gh api -X PUT repos/FreezingShock/Orvale/pulls/<n>/ccr/auto_merge -f merge_method=squash
     ```
5. Check auto-merge took: `gh api repos/FreezingShock/Orvale/pulls/<n> --jq '{state, merged, auto_merge: (.auto_merge != null)}'`.
   To pause auto-merge while a change is still open: `gh api -X DELETE repos/FreezingShock/Orvale/pulls/<n>/ccr/auto_merge`. Check the state again before you re-enable it.
6. If a required check fails, fix it on the same branch. Never disable or skip a test to get green.
7. Before you call a PR open or merged, check its number with the call above or `git log origin/main`.

Why ready, not draft: a draft that sits until green needs a human to press merge, and GitHub refuses auto-merge on a PR
that is already clean.

## 5. After merge

- GitHub deletes the head branch on merge. If a cloud session's delete is refused by the proxy, leave it and say so.
- A bug found after merge gets a follow-up PR from a fresh `origin/main`. Never push to the merged branch.
- Orvale Codex: if the merged PR touched `crates/orvale_core`, `tools/glyphs`, `tools/codex` or `docs/game/LORE.md`
  (items, blocks, armour, stats, glyphs, models, lore), run `tools/codex/update.sh /mnt/project-files/codex`. It checks
  the paths first and exits 3 in a second when nothing changed (no build); exit 0 means it rebuilt, so republish
  `/mnt/project-files/codex/index.html` to the Codex artifact (slug in `tools/codex/README.md`). No timed runs (Nathan, 11 Dec).
- Run the retrospective (five questions, about five minutes): `docs/workflow/retro.md`. Lessons go in with `tools/lesson.sh`.
- Hand back to the coordinator: PR link, one line on what to look at on which machine, the screenshots. Nathan's PC runs
  `scripts/update_and_run.bat`, then Nathan says what he saw.

## 6. Logs

Each PR adds its own files. Nothing shared is appended to, except through the helpers.

- **Session:** `memory/sessions/<YYYY-MM-DD>-<slug>.md`: **Made**, **Verified** (and how), **Not verified**, **Next**.
  Next is what the next thread for this area reads.
- **Decision:** `memory/decisions/<YYYY-MM-DD>-<slug>.md` with a title and a `Status:` line (Decided, Temporary, Planned or
  Superseded). Change an old decision by writing a new file and setting the old file's status to Superseded.
- **Frozen, never edit:** `memory/archive/DECISIONS.md`, `memory/archive/SESSION_LOG.md`.
- **Archive:** older sessions move to `memory/sessions/archive/` in a docs-only PR (rename only; fix the links).

## 7. Machines and worktrees

The PC checkout `C:\dev\Orvale` stays on `main`. Threads work in a worktree, `C:\dev\orvale-<slug>`. Table of machines and
`update_and_run` notes: `docs/workflow/screenshots-and-machines.md`.

## 8. Parallel threads and lanes

Three or four code threads at once, each in its own lane: a set of folders one thread owns. Lane table:
`docs/workflow/lanes.md`. Rules:

- One part per thread. A change to a shared file (`app/mod.rs`, `render/mod.rs`, `worker.rs`, `lib.rs`, `block.rs`,
  `Cargo.toml`) is small, and the PR says so.
- `mod` and `pub use` list conflicts are the usual failure. Rebase, keep both sets of lines, rebuild, then push.
- A PR that needs a file in another lane is the coordinator's call.
- Add pitfalls to the file for your area, or with `tools/lesson.sh`, so two threads rarely touch the same lines.

## 9. Up to date with main

The branch rule "require up to date before merging" is off (Nathan, 9 Dec 2026). Auto-merge lands a PR once its required
checks pass, even if `main` moved after they started. The workflow that merged `main` into open PRs was removed. `main`
runs `CI` on every push, so a merge that breaks `main` shows red there. Fix it with a follow-up PR from a fresh
`origin/main`. Details and the reasons: `docs/audits/2026-12-09-ci-and-build.md`.

## Branch strategy

One long-lived branch, `main`. Threads use short branches and merge by PR with auto-merge. No `integration` branch.
