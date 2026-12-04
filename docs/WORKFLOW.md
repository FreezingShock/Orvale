# How work happens on Orvale

Nathan works with a coordinator Claude and many worker threads running in parallel, each on one part of
the game or engine, each connected to his PC or his laptop.

## Starting threads

- Nathan names a thread to start, or asks the coordinator to recommend some.
- A recommended thread is one clear part with its own files: for example "water pass" (shader plus a
  new render module), "landmark: stone ring" (`gen.rs` landmark function), "journal UI".
- Two threads never own the same file. When work needs a shared file, one thread does it and the
  others wait for its merge.

## Every thread, every time

1. **Read first**: `CLAUDE.md`, `PITFALLS.md`, every file in `memory/decisions/`, the newest file in
   `memory/sessions/`, and the docs for its part (`docs/engine/` or `docs/game/`, plus
   `docs/engine/REFERENCE_DISSECTION.md` and `docs/game/BRAND_DIRECTIONS.md` for anything visual).
2. **Branch from a fresh main**: `git fetch origin main`, check `git log origin/main -1`, then
   `git switch -c <part>-<short-name> origin/main`. A stale `origin/main` hides merged work (see `PITFALLS.md`).
3. **Build it.** Engine code in `terrane_*`, game code kept out of the engine (see `CLAUDE.md`).
4. **Test it.**
   - `cargo test --release -p terrane_core` must pass.
   - `cargo build --release -p orvale_game -p orvale_launcher` must build (the game's binary is `terrane_app`).
   - If on a machine with a GPU: run the capture presets (see "Screenshots" below) and look at the PNGs
     yourself before merging. Say in the PR what you saw. Cloud threads without a GPU say so in the PR
     and rely on the capture run on the PC after merge.
   - Say plainly what was not seen running.
5. **Merge**: push, open the PR **ready for review (not a draft)**, and turn on squash auto-merge in the same
   step, while the checks are still running: `gh pr create --fill` then `gh pr merge --auto --squash`.
   The `main` ruleset is active and requires `core-tests`, `app-windows` and `app-macos`, squash only.
   Auto-merge then merges by itself once those pass, so there is no need to wait and watch. It does not
   merge before they pass. Why not wait for green first: GitHub refuses to turn on auto-merge once a PR is
   already clean, and a draft left until it is green sits there until someone presses merge by hand.
   Docs-only PRs skip the two app builds, which counts as passing (see `docs/GITHUB_SETUP.md`).
   If CI fails, fix it on the same branch.
   - In a cloud session where GitHub's GraphQL API is refused, `gh pr create` and `gh pr merge` do not work.
     Use REST instead: `gh api repos/FreezingShock/Orvale/pulls -f title=... -f head=<branch> -f base=main -f body=...`,
     then `gh api -X PUT repos/FreezingShock/Orvale/pulls/<n>/ccr/auto_merge -f merge_method=squash`.
6. **Log**: add a new file `memory/sessions/<YYYY-MM-DD>-<slug>.md` in the same PR, with the sections
   Made / Verified / Not verified / Next (what changed, how it was verified, what was not). If a decision
   changed, add a file to `memory/decisions/<YYYY-MM-DD>-<slug>.md` with a status line (Decided, Temporary,
   Planned or Superseded). Never append to `memory/SESSION_LOG.md` or `memory/DECISIONS.md`: they are frozen
   history, and every append conflicts with another thread's append.
7. **Hand back**: once merged, message the coordinator (or the thread on the machine Nathan will test
   on) with the PR link and one line on what to look at. That machine runs `update_and_run.bat`,
   which pulls `main` and starts the game, and Nathan tries it.

## Screenshots: capture mode

Take screenshots without showing the game. Capture mode draws chosen camera poses to PNG files and then
exits. The window stays hidden and no keys or mouse input is sent, so it never takes focus from whatever
Nathan is doing.

```powershell
$env:TERRANE_CAPTURE = 'preset:spawn,ring_water,far_view,shadow_close'
.\target\release\terrane_app.exe 7
```

- Built-in presets are in `presets()` in `crates/terrane_app/src/capture.rs`. PNGs go to `captures/`
  under the working folder (git ignores that folder).
- For a custom view, write a script file and set `TERRANE_CAPTURE` to its path. The format is at the top
  of `capture.rs`: `shot <name> x y z yaw pitch`, or `path <name> <steps> ...` for a fly-through.
- Build with `--release` from the checkout you are testing.
- Presets are positions on seed 7, the default seed. A new seed needs its own script.
- Every variable, preset and bench tool is listed in `docs/REFERENCE.md`.
- Never send keystrokes or clicks to Nathan's PC. Use capture mode, which needs no input.
- Headless captures run on a software renderer (Mesa lavapipe under Xvfb on Linux). They miss bugs that
  only the PC's GPU shows: the LOD crossfade (#142) broke the plaza views only on the PC and was reverted in
  #145. So any render change also needs the PC's capture run after merge, and the PR says so.

**Standing rule.** Every PR that changes how the game looks adds a preset for that feature (a new name in
`presets()` with its position, yaw and pitch), runs the presets before merging, and looks at the images.
Each visual feature gets a preset so its look can be checked again later.

## Branch strategy

**One long-lived branch: `main`.** Every thread works on a short branch and merges by PR with
auto-merge. `main` stays always-buildable because the required checks gate every merge.

An `integration` branch is not used now. It adds a second merge step and a branch that drifts, which
costs more than it saves for one person. Revisit only if `main` breaks often despite CI, or if several
threads need to combine half-finished parts before any of them is playable. If adopted: threads PR into
`integration`, a daily PR from `integration` to `main`, and the same ruleset applied to both.

## Machines

| Machine | Use |
| --- | --- |
| PC: Windows, i7-13700, RTX 3060 Ti, 16 GB, folder `C:\dev\Orvale` | Main build, test and capture machine |
| MacBook Air, folder `/Users/natea/Projects/Orvale` | Must also build; CI's `app-macos` job checks macOS on every PR. On a Mac use `./update_and_run.sh` (or `Orvale.command`) instead of the .bat |

**PC checkout rule.** `C:\dev\Orvale` is the capture station's checkout and stays on `main`. A thread that
works on the PC does it in its own git worktree, for example `C:\dev\orvale-<slug>`, and never switches the
main checkout's branch. The capture station runs the presets from `main` after each merge.
