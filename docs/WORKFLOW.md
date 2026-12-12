# How work happens on Orvale

Nathan runs a coordinator Claude and worker threads, each owning one lane (section 5). `CLAUDE.md` holds the rules, `docs/INDEX.md` says what to read for your area.
This page is the short sequence; the full PR, merge and log steps are in `docs/workflow/pr-steps.md`.

## 1. Start

1. Read `CLAUDE.md`, your row in `docs/AREAS.md` (found from `docs/INDEX.md`), and the `PITFALLS.md` sections it names. Check
   `docs/game/PRIORITIES.md` (stability gate, then entities, then underground) before you pick a task.
2. Decisions and sessions by keyword: `tools/memory_index.sh decisions <kw>` and `... sessions <kw>`. Read the two or three that match.
3. `git fetch origin main`; `git log origin/main -1 --oneline`. A stale `origin/main` hides merged work.
4. Check open PRs that own your files: `gh api "repos/FreezingShock/Orvale/pulls?state=open" --jq '.[] | "#\(.number) \(.title)"'`.
   Two threads never edit the same file. Ask the coordinator before you touch one an open PR owns.
5. Name your lane and expected files in your first message to the coordinator.
6. Branch from `origin/main`: `git switch -c <part>-<short-name> origin/main`. On the PC, use a worktree (`C:\dev\orvale-<slug>`).

## 2. Build and test

On a fresh Linux container run `sh tools/setup_linux.sh` first.

| What changed | Run |
| --- | --- |
| Any Rust | `cargo fmt --all -- --check`; `cargo test --release -p terrane_core` (includes the boundary guard) |
| `terrane_core` generation, meshing, LOD, saves | The test above. A change that must not change the world: compare digests for seeds 7, 2026, 1 with `cargo run --release -p orvale_core --bin digest` |
| `orvale_core` | `cargo test --release -p orvale_core` |
| Game, launcher or `terrane_app` | `cargo build --release -p orvale_game -p orvale_launcher --locked`, and `cargo test --release -p terrane_app` |
| Linux without ALSA | Add `--no-default-features` (`docs/pitfalls/build-and-run.md`) |
| Anything the eye judges | Section 3 |
| Docs only | Nothing to build. CI skips the two app builds |

Run builds through `tools/quiet.sh <label> <cmd>` (`docs/workflow/read-cheaply.md`). Say what you ran; never write "works" for what you did not see running.

## 3. Screenshots: visual changes

A visual PR adds a capture preset, runs it, looks at the PNGs and says what it saw in the PR (presets and timing:
`docs/workflow/screenshots-and-machines.md`). Headless captures miss GPU-only bugs, so a render change also needs a PC run
after merge. Write "GPU check pending" until the report exists, then "GPU check: pass" or "differs on <shot>", with the
report path. At most six screenshots per post.

## 4. PR and merge

Write the session log (and any decision file) first. Push, then open the PR **ready, not draft**, with squash auto-merge on
in the same step (required checks `core-tests`, `app-windows`, `app-macos`). If a player would notice the change, add a
`## Player notes` section with one `- ` bullet per change in plain words. Fix a failing check on the same branch; never
skip a test to get green. Check a PR number on GitHub before you call it open or merged.

- Where `gh` works: `gh pr create --fill`, then `gh pr merge <n> --auto --squash`.
- Cloud sessions (REST only): `gh api repos/FreezingShock/Orvale/pulls -f title=... -f head=<branch> -f base=main -f body="$(cat pr.md)"`, then
  `gh api -X PUT repos/FreezingShock/Orvale/pulls/<n>/ccr/auto_merge -f merge_method=squash`.

Details (pause auto-merge, up-to-date rule, after-merge Codex rebuild and retro, session and decision file format,
hand-back): `docs/workflow/pr-steps.md`. After a merge run the retro (`docs/workflow/retro.md`, `tools/lesson.sh`).

## 5. Parallel threads and lanes

Three or four code threads at once, each in a lane (folders one thread owns): `docs/workflow/lanes.md`. Machines: `docs/workflow/screenshots-and-machines.md`. One part per thread.
A change to a shared file (`app/mod.rs`, `render/mod.rs`, `worker.rs`, `lib.rs`, `block.rs`, `Cargo.toml`) is small, and
the PR says so. On a `mod` or `pub use` conflict, rebase, keep both sets of lines, rebuild, push. A PR that needs a file in
another lane is the coordinator's call. Add pitfalls to your area's file or with `tools/lesson.sh`.

One long-lived branch, `main`; short branches, merged by PR. "Require up to date" is off (Nathan, 9 Dec 2026).
