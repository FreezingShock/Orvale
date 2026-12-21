# How work happens on Orvale

Nathan runs a coordinator Claude and worker threads, each owning one lane (section 5). `CLAUDE.md` is the guide; this page is read on demand.
This page is the short sequence; the full PR, merge and log steps are in `docs/workflow/pr-steps.md`.

## 1. Start

1. Follow "Start" in `CLAUDE.md`.
2. `git fetch origin main`; a stale `origin/main` hides merged work. Branch from it:
   `git switch -c <part>-<short-name> origin/main`. On the PC, use a worktree (`C:\dev\orvale-<slug>`).
3. `sh tools/overlap.sh <files you plan to edit>`. Name your lane and files in your first message to the coordinator.

## 2. Build and test

The command table is in `CLAUDE.md` ("Test and render"). Also:

- A change that must not change the world (generation, meshing, LOD, saves): compare digests for seeds 7, 2026, 1 with
  `cargo run --release -p orvale_core --bin digest`.
- Linux without ALSA: add `--no-default-features` (`docs/pitfalls/build-and-run.md`).
- Docs only: nothing to build. CI skips the two app builds.

## 3. Screenshots: visual changes

A visual PR adds a capture preset, runs it, looks at the PNGs and says what it saw in the PR (presets and timing:
`docs/workflow/screenshots-and-machines.md`). Headless captures miss GPU-only bugs, so a render change also needs a PC run
after merge. Write "GPU check pending" until the report exists, then "GPU check: pass" or "differs on <shot>", with the
report path. At most six screenshots per post.

## 4. PR and merge

Write the session log with its Lessons section (and any decision file) first. Push, then open the PR **ready, not draft**, with squash auto-merge on
in the same step (required checks `core-tests`, `app-windows`; `app-macos` runs on `main` after the merge). If a player would notice the change, add a
`## Player notes` section with one `- ` bullet per change in plain words. Fix a failing check on the same branch; never
skip a test to get green. Check a PR number on GitHub before you call it open or merged.

Commands (`gh pr create`, or the REST commands for cloud sessions) and details (pause auto-merge, up-to-date rule, after-merge Codex rebuild and retro, session and decision file format,
hand-back): `docs/workflow/pr-steps.md`. After a merge run the retro (`docs/workflow/retro.md`, `tools/lesson.sh`).

## 5. Parallel threads and lanes

Three or four code threads at once, each in a lane (folders one thread owns): `docs/workflow/lanes.md`. Machines: `docs/workflow/screenshots-and-machines.md`. One part per thread.
A change to a shared file (`app/mod.rs`, `render/mod.rs`, `worker.rs`, `lib.rs`, `block.rs`, `Cargo.toml`) is small, and
the PR says so. On a `mod` or `pub use` conflict, rebase, keep both sets of lines, rebuild, push. A PR that needs a file in
another lane is the coordinator's call. Add pitfalls to your area's file or with `tools/lesson.sh`.

One long-lived branch, `main`; short branches, merged by PR. "Require up to date" is off (Nathan, 9 Dec 2026).
