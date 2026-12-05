# How work happens on Orvale

Nathan runs a coordinator Claude and several worker threads at once. Each thread owns one part of the game or engine (a
lane, section 8) and works on Nathan's PC or his MacBook. `CLAUDE.md` holds the rules. `docs/INDEX.md` says what to read
for your area. This page is the sequence every thread follows, from the first read to the hand-back. Rarely needed
detail (the machines' setup, the one-time update-rule setup) is in `docs/workflow/`.

## 1. Start

1. Read `CLAUDE.md`, then the row of `docs/INDEX.md` for your area, then the `PITFALLS.md` sections it names. The index
   of `PITFALLS.md` says which area file to read.
2. Find the decisions and sessions for your area, and read only what they list:
   ```sh
   tools/memory_index.sh decisions <keyword>
   tools/memory_index.sh sessions <keyword>
   ```
3. Fetch and check the base. A stale `origin/main` hides merged work.
   ```sh
   git fetch origin main
   git log origin/main -1 --oneline
   ```
4. Check which open PRs own your files, before you edit anything:
   ```sh
   gh api "repos/FreezingShock/Orvale/pulls?state=open" --jq '.[] | "#\(.number) \(.title)"'
   ```
   Two threads never edit the same file. If an open PR owns a file you need, tell the coordinator and wait for its merge
   or a freeze window it names. Ask before you rebase someone else's branch.
5. Name your lane (section 8) in your first message to the coordinator, and list the files you expect to change. Two open
   PRs in one lane are the coordinator's call to sequence.
6. Branch from `origin/main`: `git switch -c <part>-<short-name> origin/main`. On the PC, use a worktree (section 7).
   In a cloud session, use the branch the session names.

## 2. Build and test

Run what the change touches. CI runs the same commands on every PR.

| What changed | Run |
| --- | --- |
| Any Rust | `cargo fmt --all -- --check`. `cargo test --release -p terrane_core` (this includes the boundary guard, `tests/boundaries.rs`) |
| `terrane_core` (world, generation, meshing, LOD, saves) | The test above. For a change that must not change the world, compare the digests for seeds 7, 2026 and 1 before and after: `cargo run --release -p orvale_core --bin digest`. Equal lines mean the world did not change. A new biome also needs `gencache.rs` and the four places in `docs/pitfalls/worldgen.md` |
| `crates/orvale_core` (rules, data, village, placement, palette) | `cargo test --release -p orvale_core` |
| Game or launcher code, or `terrane_app` | `cargo build --release -p orvale_game -p orvale_launcher --locked`. This is CI's command. It builds the game exe (`terrane_app.exe`) and the launcher. `cargo build -p terrane_app` builds only the library. Also `cargo test --release -p terrane_app` |
| Linux without ALSA | Add `--no-default-features` to the app build and test (`docs/pitfalls/build-and-run.md`) |
| Anything the eye judges | Section 3 |
| Docs only | Nothing to build. CI skips the two app builds on a docs-only PR |

Keep clippy on the core clean: `cargo clippy --release -p terrane_core --all-targets`. `PITFALLS.md` records two warnings reported on 4 Dec, so check the count before you claim zero. Lint fixes go in their own PR.

Say what you ran. "Compiles on Linux, core tests pass" is a complete report. Do not write "works" for anything you did not
see running.

## 3. Screenshots: visual changes

Detail (presets, capture variables, timing runs, what the PC run must check) is in `docs/workflow/screenshots-and-machines.md`. Short version: a visual PR adds a capture preset, runs it, looks at the PNGs, and says in the PR what it saw. Headless captures miss GPU-only bugs, so a render change also needs the PC run after merge. Post the screenshots in the hand-back, six at most per post.

## 4. Commit, push and open the PR

1. Write the session log and any decision log first (section 6), so the PR is complete when it opens.
2. Commit. The message says what changed and why.
3. Push: `git push -u origin <branch>`. Retry network errors up to four times with backoff.
4. Open the PR **ready for review, not as a draft**, and turn on squash auto-merge in the same step, while the checks are
   still running. The `main` ruleset requires `core-tests`, `app-windows` and `app-macos`, and requires the PR to contain
   the latest `main`. Auto-merge waits for all of that. Do not merge `main` into your branch by hand: `update-open-prs.yml`
   does it (section 9).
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
7. Before you describe a PR as open or merged, check its number with the call above, or read `git log origin/main`.

Why not wait for green first: a draft left until it passes sits there until someone presses merge by hand, and GitHub
will not turn on auto-merge for a PR that is already clean.

CI detail: a docs-only PR (every file under `docs/`, `memory/`, `brand/`, or a top-level `*.md`) skips the two app builds, and
a skipped job counts as passing. The rule lives in the `changes` job of `ci.yml`.

## 5. After merge

- GitHub deletes the head branch on merge. If a cloud session's branch delete is refused by the proxy, leave it and say so.
- A bug found after your PR merged: do not push to the merged branch, because the fix lands nowhere. Open a follow-up PR
  from a fresh `origin/main`.
- Hand back: message the coordinator with the PR link, one line on what to look at on which machine, and the screenshots.
  The PC then runs `scripts/update_and_run.bat`, which pulls `main`, builds and starts the game. Nathan says what he saw.
  Render changes need the PC run before anyone calls them checked.

## 6. Logs

Each PR adds its own files. Nothing shared is appended to.

- **Session:** `memory/sessions/<YYYY-MM-DD>-<slug>.md`, with the sections **Made**, **Verified** (and how), **Not verified**
  and **Next**. Keep it as short as the facts allow. Next is the list the next thread for this area reads.
- **Decision:** `memory/decisions/<YYYY-MM-DD>-<slug>.md`, with a title line and a `Status:` line: Decided, Temporary,
  Planned or Superseded. Change an old decision by writing a new file that supersedes it, and changing only the old file's
  status line.
- **Frozen, never edit:** `memory/archive/DECISIONS.md`, `memory/archive/SESSION_LOG.md`.
- **Archive:** `memory/sessions/` keeps only the last two days of logs at the top level. Older ones go to `memory/sessions/archive/`
  in a docs-only PR: rename only, and fix the links to them (`grep -rl 'memory/sessions/<date>'`). `tools/memory_index.sh sessions`
  lists both folders, so archiving costs nothing when you search.

## 7. Machines and worktrees

The table of machines, folders and worktree rules, and the notes on `update_and_run`, are in `docs/workflow/screenshots-and-machines.md`. Rule that matters everywhere: the PC checkout `C:\dev\Orvale` stays on `main`, and threads work in a worktree (`C:\dev\orvale-<slug>`).

## 8. Parallel threads and lanes

Run three or four code threads at once, each in its own lane. A lane is a set of folders that one thread owns. Two threads
in different lanes rarely collide. The shared files are where they do.

| Lane | Owns | Shared files: small edit, say so in the PR |
| --- | --- | --- |
| Engine rendering | `crates/terrane_app/src/render/`, `shader.wgsl`, `water.wgsl`, `atmosphere.wgsl`, `actor.wgsl`, `glass.rs`, `crates/terrane_props`, `crates/terrane_ui` | `app/mod.rs`, `render/mod.rs` |
| Worldgen and terrain | `terrane_core/src/` `gen.rs`, `terrain.rs`, `tree.rs`, `foliage.rs`, `plan.rs`, `salt.rs`, `seabed.rs`, `gencache.rs` | `block.rs`, `lib.rs` |
| Chunks, LOD, saves | `terrane_core/src/` `world.rs`, `chunk.rs`, `lod.rs`, `region.rs`, `edit.rs`, `mesh.rs`; `terrane_app/src/worker.rs`, `pool.rs`, `mesher.rs` | `worker.rs`, `lib.rs` |
| Player and character | `terrane_core/src/` `player.rs`, `camera.rs`; `terrane_app/src/player.rs`, `actor.rs`, `app/character.rs`, `app/hand.rs`; `orvale/src/character*.rs` | `app/mod.rs` |
| Menus, Hearthbook, HUD | `crates/orvale_game/src/menu/`, `terrane_app/src/menu/`, `terrane_app/src/hud/`, `orvale/src/hub/`, `orvale/src/buttons/` | `menu/mod.rs`, `settings.rs` |
| Items, breaking, crafting | `orvale/src/gameplay/`, `breaking.rs`, `mining.rs`, `catalog.rs`, `item_look.rs` | `ids.rs`, `blocks.rs` |
| Village and spawn | `orvale/src/village.rs`, `sea_props.rs`, `seasons.rs`, `ground.rs` | none |
| Sound | `orvale/src/sound/` | `settings.rs` |
| Launcher and updater | `crates/orvale_launcher/`, `orvale/src/update.rs`, `update_and_run.*`, `scripts/run.bat` | none |
| Tooling, CI, docs | `.github/`, `tools/`, `docs/`, `memory/`, `PITFALLS.md`, `CLAUDE.md` | `ci.yml`, `CLAUDE.md`, `PITFALLS.md` |

Rules that keep lanes apart:

- One part per thread, with its own files. Keep a change to a shared file small and say so in the PR.
- A conflict in a `lib.rs`, `main.rs` or `mod.rs` list (`mod` and `pub use` lines) is the usual parallel-thread failure.
  Rebase on `origin/main`, keep both sets of lines, and rebuild before you push. Do not take one side silently.
- Add lines to `PITFALLS.md` in the file for your area, so two threads rarely touch the same lines. On a conflict,
  keep both.
- A PR that needs a file in another lane is the coordinator's call: say which file and why, and wait for that lane's PR.
- A PR that sits open for days goes stale. `update-open-prs.yml` keeps an auto-merge PR current with `main` after each merge,
  but it cannot resolve a conflict. A PR with a conflict is rebased by its thread, or the coordinator closes it. Do not leave a PR as a draft.

## 9. Up to date with main: why

**Why.** Two PRs can each pass CI on their own branch and still break `main` once both are merged. That happened on 4 Dec
2026 with #283 and #286, and #288 fixed it. Requiring each PR to contain the latest `main` closes the gap: the checks
then test the exact code that will land. Merge queue would do the same job, but GitHub offers it only for
organization-owned repositories, and this one belongs to a user account.

**What runs.** `.github/workflows/update-open-prs.yml` runs after every push to `main`. For each open, non-draft PR with
auto-merge on, it merges `main` into the PR branch. The new head commit starts `core-tests`, `app-windows` and
`app-macos` again, and auto-merge lands the PR once they pass against the new `main`. A PR that conflicts with `main`
cannot be updated by the workflow. Its run then reports an error naming the PR, and that PR needs a rebase by its thread.

**Setup.** Once, by Nathan: the token, the secret and the ruleset. The steps are in `docs/workflow/update-rule-setup.md`.

## Branch strategy

One long-lived branch: `main`. Threads use short branches and merge by PR with auto-merge. `main` stays buildable because
the required checks gate every merge. An `integration` branch is not used. Revisit only if `main` breaks often despite CI.
