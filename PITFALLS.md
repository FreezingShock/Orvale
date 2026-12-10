# Pitfalls

Things that already went wrong, or nearly did. Read this file and the area file for your task before you start. Add
to it when you hit a new one (one line on what happened, one on what to do instead). Put the line in the file for its
area, or in **Code** or **Repo and parallel threads** if it applies everywhere.

This file holds what every thread needs: **Code** (rules for any change to the Rust) and **Repo and parallel threads**
(how threads and PRs collide). About 8 KB. The area files are read only when your task is in that area:

| Area | File | Read it when you touch |
| --- | --- | --- |
| Build and run | `docs/pitfalls/build-and-run.md` | Building, running the game, the launcher, Linux containers, timings on a machine |
| Worldgen, biomes, landmarks, trees, plants | `docs/pitfalls/worldgen.md` | `terrane_core` generation, `terrain.rs`, `tree.rs`, `foliage.rs`, `gencache.rs`, landmarks, the spawn plaza ground |
| Chunks, LOD, edits, saves, player, culling | `docs/pitfalls/engine-world-lod-player.md` | `world.rs`, `chunk.rs`, `lod.rs`, `edit.rs`, `region.rs`, `player.rs`, `cull.rs`, loading threads |
| Look, rendering, menus, captures | `docs/pitfalls/look-and-rendering.md` | Shaders, sky, shadows, glass, water, menus, HUD looks, capture presets |
| Items, recipes, drops | `docs/pitfalls/items-and-recipes.md` | `gameplay/`, `loot.rs`, `recipe.rs`, any new recipe |

## Code

- **The engine still names the game in 26 files (checked 6 Dec 2026, main `120531c`; the 5 Dec count of 36 was stale).** `terrane_app` depends on `orvale_core` (see its
  `Cargo.toml`), and the files in `KNOWN_BREAKS` (`crates/terrane_core/tests/boundaries.rs`) name the game. The spawn
  village (S1) and the plant rules (S3) have moved to the game. The rest moves in the stages of
  `memory/decisions/2026/2026-12-04-engine-game-split.md`. Do not add a file to the list: the guard fails the PR. Make the file
  generic instead. The live list is `KNOWN_BREAKS`, not this count.
- **Check fmt and clippy on the PR's own branch.** Run `cargo fmt --all -- --check` and the clippy command in
  `docs/WORKFLOW.md` on that branch before merging. A green run from an older commit says nothing about the new one.
- **`terrane_core` must have zero dependencies.** CI fails if one is added. Put anything needing a crate
  in `terrane_app` or a new crate.
- **wgpu is pinned to 24 on purpose.** The renderer was written against the 24 API without a compiler.
  Do not bump it in passing; it is its own task. Its history is in the frozen `memory/archive/DECISIONS.md`, and the pin is in `Cargo.toml` (`wgpu = "24.0"`).
- **Generation must not depend on load order.** Never read a neighbouring chunk while generating; derive
  everything from the seed and world position. Landmark shapes are functions for the same reason.
- **rustfmt is clean on main; keep it that way.** Run `cargo fmt --all` before every PR. Do not mix a
  whole-repo reformat into a feature PR; do it as its own PR.
- **Clippy on `terrane_core` must stay at zero warnings, and two were reported on 4 Dec in `anim.rs`.** Check the count
  on your branch (`docs/WORKFLOW.md`, section 2). Lint fixes go in a small PR of their own.
- **A speed change that must not change the world needs a digest.** #162 (chunk decode, water faces, noise) was
  checked by an FNV digest over every chunk's blocks and mesh quads, on seeds 7, 2026 and 1. Do the same for any
  generation or meshing change, or it is not known to be bit-identical.
- **A timing without its machine is not a result.** Every number needs the core count, the seed and whether it
  was measured or read. The 4-core Linux box scales to 4 threads and nothing more: the cap of 16 mesh threads
  and the 22-thread numbers are waiting for the PC's `parbench` run. Say which is which.
- **The 4-core cloud box cannot measure thread counts above 4.** Its `parbench` rows at 8 to 22 threads show
  oversubscription only. The 8 to 24 thread numbers come from Nathan's PC and Mac.

## Repo and parallel threads

- **The repo is public.** Never commit the @cezoram_ frames, contact sheets, saves, `.env` files, keys or
  tokens. `.gitignore` covers the known ones; check `git status` before every commit.
- **Two threads editing the same file collide.** Each thread owns the files of its part. If you must
  touch a shared file (`app/mod.rs`, `render/mod.rs`, `worker.rs`, `lib.rs`, `block.rs`, `Cargo.toml`), keep the change small and say so
  in the PR. `docs/WORKFLOW.md`, section 8, has the lanes.
- **Branches are deleted after merge.** Start every task from a fresh `origin/main` (`git fetch origin main`), never from
  an old branch.
- **A stale `origin/main` hides merged work.** The audit read docs that were 36 commits behind the remote.
  Run `git fetch origin main` before you read `docs/` or the code, and check `git log origin/main -1`.
- **The boundary guard fails `core-tests` on a new game name in an engine file.** `boundaries.rs` lists the engine files
  that still name the game. A new `use orvale_core::...`, or the word "Orvale" in a new engine file, fails the PR. Rename it
  generically or move the code to the game crate. Adding a line to the list needs a decision file first.
- **A fix pushed after its PR has merged lands nowhere.** The branch is already in `main`. Open a follow-up PR from a
  fresh `origin/main` (`docs/WORKFLOW.md`, section 5).
- **Parallel PRs collide in `lib.rs`, `main.rs` and `mod.rs` lists.** Two threads each add a `mod` or `pub use` line in
  the same place. Rebase on `origin/main`, keep both lines, rebuild, then push. Do not resolve it by taking one side.
- **A cloud session's branch delete can be refused by the proxy.** GitHub already deletes head branches on merge. Do not
  retry the delete, and say so in the hand-back if it matters.
- **`scripts/update_and_run.bat` runs `git switch main` in the folder it is in.** Run it only in `C:\dev\Orvale`, never in a
  worktree, or the worktree leaves its branch. It skips the build only when its build stamp equals `HEAD` and the launcher
  exe exists. `scripts/update_and_run.sh` uses the same stamp and skip rule, and starts the previous build (exit 3) when a build fails.
- **`main` is protected.** Direct pushes and force pushes are refused. Use a PR with auto-merge.
- **Two green PRs can still break `main` together.** #283 and #286 each passed CI on their own branch and then broke
  `main` once both merged (fixed in #288). Merge queue is not available on this user-owned repo. The fix is "Require
  branches to be up to date" plus `update-open-prs.yml`. Do not merge a PR that is behind `main` by hand, and do not
  turn the rule off to get a PR through. See `docs/WORKFLOW.md`, section 9.
- **Open the PR ready, with auto-merge on, in the same step.** A draft left until it turns green sits there, and
  GitHub refuses auto-merge once a PR is already clean. Nathan then has to press merge by hand. Open it ready,
  turn on `gh pr merge --auto --squash` at once, and let the required checks decide.
- **Cloud sessions cannot use GitHub's GraphQL API.** `gh pr create` and `gh pr merge` fail there. Use the REST
  routes in `docs/WORKFLOW.md`, section 4.
- **Check a PR number before you call it merged or open.** On 4 Dec 2026 a coordinator note listed #163 as merged
  while it was still open, and the docs were then written against that. #163 merged later that day. Run
  `gh api repos/FreezingShock/Orvale/pulls/<n>` (or read `git log origin/main`) before you describe a PR.
- **The PC checkout stays on `main`.** `C:\dev\Orvale` is the capture station's checkout. A thread that switches
  its branch breaks the capture runs. Work in a worktree, for example `C:\dev\orvale-<slug>`.
- **Never put `paths-ignore` on the whole CI workflow.** A skipped workflow reports no check, so the
  required checks sit at "waiting" and auto-merge never fires. Skip single jobs with `if:` instead
  (see `changes` in `ci.yml`).

## Added by retrospective

- **Input script with no checks passed silently.** The GPU check read only the exit code, so a scripted-input file that printed no PASS or FAIL line (no `expect` and no `log` check) would pass. Three creative scripts had stale hotbar coordinates and an old item key. Instead: end each script with `expect` lines, and the GPU check now fails any script whose report has no PASS or FAIL line. Measure hotbar and grid coordinates from a screenshot before writing a script.
- **Pause auto-merge with DELETE.** CLAUDE.md and WORKFLOW give only the PUT call to turn auto-merge on. Pausing it took a DELETE on the same ccr path, which was not written down. Instead: Pause: gh api -X DELETE repos/FreezingShock/Orvale/pulls/<n>/ccr/auto_merge. Re-enable: the PUT call. Check with a fresh fetch after each.
- **Headless captures need a virtual display.** Captures ran through xvfb-run with lavapipe. The command was found by reading old logs, not in docs/REFERENCE.md. Instead: Run: xvfb-run -a -s '-screen 0 1600x1000x24' env TERRANE_CAPTURE=preset:... TERRANE_CAPTURE_HOLD=2 target/release/terrane_app. Say the render is software, not the GPU.
- **PR body built inline with a shell substitution.** A PR body passed as printf inside a command substitution, followed by a jq argument, swallowed the jq text into the body (PR #631, fixed by PATCH with a JSON file). Instead: Write the body to a file, build JSON with python3 json.dumps, and send it with gh api --input.
- **A merged PR deletes its head branch.** After #631 merged, the head branch was gone, so the next push to the same name was a clean new branch from main (PR #634). A force-push was not needed and was refused by the permission check. Instead: After a merge, branch from origin/main and push normally; if the old name is still on origin, stop and ask rather than force.
- **Area flag broke its children.** PR #635 set interactable(false) on the Pack's egui Area to stop a gap click. The bag rows under it then ignored clicks, and only a click test caught it. egui 0.37 Area sense is set by .sense(); interactable(false) also disables children. Instead: Change an Area's flags only with a script that clicks every row of the widgets under it (see docs/workflow/input-scripts/inventory_rows.input).
- **Push to the branch named in the thread's instructions.** PR #657 was first pushed to a branch named from the task title. The thread's instructions named claude/project-thread-vxbncc. The stray branch remote delete was refused by the proxy. Instead: Read the branch name from the instructions before the first push; if one is pushed by mistake, say so in the PR and do not retry the delete.
- **A fixed grid that overflows drops items without a warning.** The attribute subpage broke out of its slot loop when a row passed the panel bottom. With nine stats and four columns, the ninth stat vanished and the grid sat over the header. Instead: Size the grid from the item count (here five columns), and check the capture shows every item in the list.
- **Stats must not share the mesh queue.** The world thread sent the debug stats on the mesh channel. The app takes 48 messages a frame in order, so after a teleport the readout lagged up to 44 s (PR #675). Instead: Send slow, latest-only data through a latest-value slot that the app reads each frame, not a message queue.
- **A flight script may cross no biome.** A forward flight for 40 s stayed in one biome, so the shots showed no card and proved nothing. Use stand (teleport) to cross biomes, and check the log for the biome before trusting a shot. Instead: Pick the crossing method and check the report or the sampled biome first. A shot set with no state change is not a test.
- **Single-preset capture panics after writing.** preset:hud_book exits 101 with an index error in capture.rs:108 after the PNG is written (only one pose). Instead: Check the PNG exists and is complete before treating the exit code as a failure, or pass two presets to avoid the path. Checked 8 Dec on Linux lavapipe.
- **Format before you push.** Door PR went red on the lint job: cargo fmt --check, after a rebase and hand edits. Instead: Run cargo fmt --all before every push; CI runs the check.
- **Widening block ids.** The u16 change left the registry, the ids test and two asserts at 256. Adding 80 blocks failed core-tests. Instead: Grep for 256 and 'one byte' when a table grows. Test the table count after a change to block ids.
- **Block list merges collide.** A stairs PR conflicted with terrain, doors and the creative and item lists three times while main moved. Instead: Put a new table set in its own const block after the last set. Merge main before you open a PR and again just before auto-merge.
- **Scripted expect counts from the wrong sum.** A placement script expected 8 items after two placements and a break. The report said 7, which was correct. Instead: Work out each expected count from the actions before it, and say the sum in a comment.
- **Aim name is the drop name.** The script's expect aimed read profile.block_name, which maps every stair state to its drop name, so a correct upside-down stair looked like the bottom one. Instead: Read the block's own name (blocks::def(id).name) for a check; use the drop name only for hardness and drops. Checked: headless stairs_place.input 4 of 4 PASS.
- **Lint job runs clippy, not only fmt.** PR #726 failed the lint job on clippy approx_constant: a 0.3183099 literal in a new leaf hash. The job runs fmt and clippy, so a fmt-only check passes while CI fails. Instead: Before every push run cargo fmt --all -- --check and cargo clippy --release -p <crate> -- -D clippy::approx_constant, the same as the lint job. Use std::f32::consts for pi-like constants.
- **Auto-merge can land a PR behind main.** PR #662 reported 'behind' while CI ran, then merged on its own once the base was updated. Nothing was stuck. Instead: Check mergeable_state before calling a PR stuck. 'behind' with CI running is the update-branch step, not a failure.
- **Block-table tests hard-code the last block.** Adding a block after the stairs broke three tests that named the last id and counted the table. Instead: Give the new block a named offset in the test (pane = 1) and assert the new last block by name.
- **Push only to the designated branch.** Work went to a new claude/glass-panes branch, which the session rules do not allow. The remote delete was refused, so it stays for Nate to remove. Instead: Push to the branch the session names. If a stray branch is created, say so in the thread and ask for it to be deleted.
- **Check the brief before opening the PR.** PR 733 shipped opaque, walkable panes. The brief asked for see-through and a collider, and I caught it only after merge. Instead: List each ask in the brief as done or not done in the PR body before opening it.
- **Run cargo fmt --check before push.** PR 638's first push failed the lint check on rustfmt line breaks in a new bin; core tests had passed locally. Instead: Run cargo fmt --all -- --check before each push, next to cargo test.
- **egui click lost on a plain button.** A tab click sometimes did nothing in headless runs: egui paired the press and release on different widgets, so Response.clicked() stayed false while the pointer was over the tab (the creative tabs, 9 Dec). Found with a debug print of hover and clicked per frame. Instead: For a row of buttons whose clicks must not drop, arm on primary_pressed under the pointer and decide on primary_released from the pointer positions (menu/creative.rs tab_click). Check with a scripted click on each button.
- **egui focus request needs repeating.** Requesting focus for a text field only on the frame a window opened did not stick: focus was gone the next frame, so typed text went nowhere (9 Dec, creative search). Only the one-frame request was tried; the per-frame request works. Instead: Request focus each frame the window has none (menu/creative.rs show). Verify with an injected text event (menu type) and an expect on the field's text.
- **Game word in an engine-side comment.** PR #740 put the word Hearthbook in a comment in terrane_app/src/hud/hide.rs. The boundary guard (boundaries.rs, S2) failed core-tests, and the fix was a one-word edit. Instead: Run cargo test -p terrane_core --test boundaries before every push that touches terrane_* files. Write game names as neutral words in engine comments.
- **Run fmt before push.** PR #740 pushed unformatted slide calls, and lint failed on cargo fmt --all -- --check. Instead: Run cargo fmt --all -- --check before every push. It takes seconds and matches the CI lint job.
- **Preset cannot set a seed by name.** A capture preset took its seed from the first command-line argument, so a name like trail_s2026 drew seed 7 unless the pose set one (Pose.seed). Instead: Set seed: Some(n) on the pose for each preset that needs its own world, as trail_s* in capture.rs (PR #697).
- **Long builds outlast the 120 s shell limit.** A release build of orvale_game ran past the 120 s tool timeout and was moved to background. Instead: Run cargo build in the background and poll its log file. Never pipe it into tail while it runs, or the log stays empty until it ends.
- **Test fixture can contradict its own name.** A new test asserted a neighbour did not spill, but its fixture put the spilling block on the other side. It passed on the first run only because the name and the setup were read apart. Instead: Write the expected value by hand from the fixture before running. Print the rank table and the cells in the test comment.
- **Branch from main, not from the PR head, for a lesson PR.** A lesson PR was planned on the feature branch while that PR still had auto-merge pending. Instead: Branch fresh from origin/main for each docs PR (docs/WORKFLOW.md section 5).
- **A blocked PR with queued checks is not stuck.** Three PRs showed mergeable_state blocked for 30 minutes. The branch was current, and update-branch returned 422 'no new commits', so nothing was wrong with the PR. The checks were queued. Instead: Read the check-runs on the head SHA first. Only use update-branch when the PR is behind the base. A 422 from update-branch means it is already current.
- **Chain a check before a commit.** A cargo check failed, but a trailing echo in the same shell chain let the commit and push run, so a broken commit reached the branch (fixed in the next commit). Instead: Run the check on its own line and stop on failure (set -e, or check the exit code before git commit). Never end a check with a bare echo inside an && chain.
- **Run the CI formatter before pushing.** The lint job failed on cargo fmt after a wide retype, after the branch was already pushed. Instead: Run cargo fmt --all -- --check before each push; it is the first CI lint step.
- **Retype by compiler errors, not by regex.** A sed that changed every u8 on a line over-applied: crack stage, colours, GRID and Pick.block all changed type and had to be reverted one by one. Instead: Change one declaration, then follow the compiler errors. Do not sed a type name across a crate.
- **A bench with identical bytes across a format change.** regionbench printed the same byte counts (310985 total, 804 per flush) before and after the u8 to u16 format change, so it does not measure the entry width. The bench was not checked against a known change. Instead: Before you trust a size bench, make it fail on a known change: run it on the pre-change commit and the post-change commit and confirm the numbers differ.
- **Bench load and memory once is not enough.** Load and memory were each run once, so the comparison to main is within noise but not measured. Instead: Run each bench at least three times on each side and report the spread, not one number.
- **Linux check misses platform-gated code.** Removing an import that Linux reports unused broke the macOS build: the only use sat under cfg(target_os = "macos"), so cargo check on Linux never compiled it (PR #734, caught by app-macos). Instead: Before removing an import or item, grep the file for cfg(target_os) and cfg(windows) blocks that might use it. Let CI's macOS and Windows jobs confirm it.
- **Test-only uses look like dead code.** OVERLAY_LAYERS and rehydrate are read only by test modules, so the non-test build warns they are unused (PR #737). Instead: Mark them #[cfg(test)] rather than delete them. Check the test modules first with grep.
- **Headless shots cannot catch a short animation.** Shots wait for frames, so every shot after a click on the 0.42 s door swing landed after it ended. Instead: Check an animation by its maths in a unit test and its end states headless; leave the mid-turn look for a real GPU run.
- **Block table is append-only, and new sections go after the last one.** Terrain, doors, stairs and the glass pane all landed in the block table. Each one, added in the middle or after another section's id, forced an id renumber or a merge conflict with main. The stair table and the glass pane conflicted with this branch after main moved, and two more merges followed. Instead: Append a new section at the very end of the table, after every section already on main. Merge main right before you open the PR, and again when GitHub says dirty. Check the digests for seeds 7, 2026 and 1 against main.
- **Hardcoded counts in tests break when a block family grows.** Adding five stair materials changed the sprite count that sprites::names_are_unique_and_count_is_stable checks. The failure showed as a bare left and right number, with no hint which family changed. Instead: When a family grows, add the count per new member to the assertion with a comment, the way the stair sprites now do. Run the test that names the family first.
- **A const base lookup must cover every table a block can come from.** base_def searched only BASE_DEFS and WOOD_DEFS, so a stair built on a terrain block would have panicked at build time. The compile error points at a panic message, not the missing table. Instead: When a new block table feeds a stair, slab or fence, add it to every lookup that the build reads. The build fails at compile time, so run cargo build on orvale_core first.
- **A capture preset can panic after its last shot.** Capture::current() indexed past the end once every pose was done, so the last frame exited with status 101 after the shot was saved. Three threads hit it. Instead: current() now clamps to the last pose (PR #703, with a unit test). A preset that exits non-zero is a bug, even when its shot is saved; check the exit code as well as the file.
- **A local branch can drift from its remote.** The local terrain branch had lost its own commits after an earlier checkout, so a plain push was rejected as non-fast-forward. Recovered by building a merge commit with the remote branch and main as parents, from the tree already tested. Instead: Before merging main into a reused branch, reset it to origin/<branch> and check that the remote head is an ancestor of HEAD. Do not force-push.
- **Run cargo fmt before pushing.** PR #731's first push failed the lint job on rustfmt alone (two new files were not formatted). Run cargo fmt --all -- --check before every push; it takes seconds. Instead: cargo fmt --all, then git diff --stat to confirm only your files changed, then push. Checked on Linux; CI lint is the same check.
- **Window state set inside an optional stats block.** The first-frame flag that shows the game window and starts the splash was set only inside the frame-stats block, so with stats off the splash ran to its 8 s cap and the window waited for the 3 s fallback. Found on the PC by reading the log (PR #731). Instead: Set state the window depends on in the frame path itself, outside any diagnostics switch, and check the flag with the switch off. Verified by the Xvfb log with TERRANE_SPLASH_LOG=1 and by a PC run.
- **Read the build pitfalls before the first Linux build.** A cloud Linux build failed in alsa-sys and apt could not find packages, though docs/pitfalls/build-and-run.md already says to apt-get update and install libasound2-dev, pkg-config and the X11 libs; it cost two failed commands (10 Dec). Instead: Before the first cargo build on a fresh Linux container, read docs/pitfalls/build-and-run.md and run its install line.
- **cargo fmt --all rewrites a file you did not touch.** On 10 Dec main had an unformatted terrane_core/src/tree.rs, so cargo fmt --all changed it and it nearly rode along in a feature PR. Instead: Run cargo fmt --all, then git checkout that file (or rustfmt only your own files); format main's drift in its own PR.
- **Scripted `click` is lost on a slow frame.** egui ignores a press held over 0.8 s, and a lavapipe frame takes about that long, so headless `click` lines silently did nothing in the recipe viewer script (10 Dec). Instead: use `mouse move`, `wait 3`, `mouse down left`, `mouse up left` (docs/workflow/scripted-input.md).
- **Marcellus draws 1 as I and 0 as O.** "Made 1" and "Starred 0" read "Made I", "Starred O" on the recipe viewer chips (10 Dec). Instead: draw counts and other numerals in the body font (Spectral); keep Marcellus for words.

- **cargo fmt reformats unrelated files.** Running cargo fmt --all on a feature branch reformatted terrane_core gen.rs and launcher main.rs code the PR did not touch. Instead: Run cargo fmt on the touched crates only, check git diff --stat, and revert unrelated files before commit (keep whole-repo formatting in its own PR).
- **Stale notes name duplicates that are gone.** PATTERNS.md said the launcher's bevel_points had its own corner list; it already called chamfer_corners, and a doc comment for a removed Play button sat above it. Instead: Before acting on a note that says a duplicate exists, grep for it. Then fix the note in the same PR.
- **Auto-merge lands while you add to the PR.** A follow-up commit was pushed to #881's branch after auto-merge had already merged it, so it reached no PR (10 Dec). Instead: Check the PR state (gh api repos/FreezingShock/Orvale/pulls/<n> --jq .merged) before pushing more work to a ready auto-merge PR; if merged, open a new branch from origin/main.
- **Pushed to a stray branch.** Mid-task I pushed the work to claude/flowing-water, a name the session did not assign, so a second branch with the same commit was left behind. Only claude/project-thread-bmb9o7 was assigned. Instead: Push only to the assigned branch. Check the name in the session context before every push. If a stray push happens, say so and ask for it to be deleted.
- **Ready-for-review route is ready_for_review.** Marking a PR ready guessed the route name and got 404 or a route list; the working route is POST pulls/<n>/ccr/ready_for_review, and a draft refuses auto-merge until then. Instead: Use POST repos/FreezingShock/Orvale/pulls/<n>/ccr/ready_for_review, then PUT .../ccr/auto_merge. Check draft=false with a fresh fetch first.
- **A check cancelled on the first run.** The app-macos job on #516 was cancelled on its first run, with the other checks green. Its cause was not read before the re-run. Instead: Read why a job was cancelled before re-running it. Re-run only once, and say what the cancel reason was.
- **Fixed array sizes break other crates silently.** Adding eight block ids changed DEFS from 72 to 80 entries; a hard-coded [&str; 72] in orvale_core/ids.rs broke only the no-ALSA app build, not the core tests. Instead: After adding a block id, build every crate that reads the table (orvale_core and terrane_app with --no-default-features), not only terrane_core.
- **A stop hook can flag a local branch name that differs from its push target.** After #551, the local branch was named hearthbook-gray-overlay while it pushed to claude/project-thread-t2ffrd, and a stop hook reported unpushed commits. A stray remote branch hearthbook-gray-overlay also remains: the proxy refused its delete. Instead: Name the local branch after the assigned remote branch (git switch -c <assigned> origin/main), and push with git push -u origin HEAD:<assigned>. Ask Nathan to delete any stray branch by hand.
- **Hidden window never paints on Windows.** The game window was created hidden and shown from the frame loop. A hidden window gets no paint events on Windows, so no frame drew and the window never appeared (PR 489, reverted by 496). Linux Xvfb still paints hidden windows, so the headless capture passed. Instead: Do not create a window hidden and wait for a paint to show it. Show it at creation, or drive frames from about_to_wait until it shows. A window-start change needs a real Windows run before merge, not only a headless capture.
- **Scripted branch name typo pushed to a stray branch.** A cherry-pick was pushed to claude/launch-splash before checking the assigned branch name. The proxy refuses branch deletes, so the stray branch stays until Nate deletes it. Instead: Check the assigned branch name in the thread before the first push, and push only there.
- **Scripted clicks need the layout at the run's window size.** A keybind check clicked a row at y 601 at 1280x720. That was the search box below the fold, so the binds were typed into it and the check failed with no error. The PC GPU run then missed clicks that headless had hit: a hit area sits lower than the painted button, and headless and the GPU disagree on it. Verified: the fixed script passes 11/11 headless, the GPU run is the real test (keybinds_rebind_check). Instead: Scroll the list to the target row first, measure its position in a shot, click the middle of the button, and read the shot when a check fails. A click that lands on a text field types silently.
- **Retired project name fails the drift check in new docs.** A new doc in docs/game/ used the retired name in a gap-list line; core-tests failed on the drift check, not on tests. Instead: Before pushing any docs PR, run sh tools/check_drift.sh locally and grep new text for retired names.
- **Auto-merge stalls when main moves under a PR.** PR #572 went dirty twice while it waited for CI, because main kept moving (lantern fade, map changes). Each time, auto-merge stopped until the branch was merged up to main. Instead: Merge origin/main into the branch just before turning on auto-merge, then again if the PR goes dirty. Resolve by keeping both sides when both only added code (checked: 4 lamp tests and the outline tests still pass).
- **Time gates under headless fps.** Headless xvfb runs at about 6 fps, so a 0.3 s timeout fired on 232 of 627 chunk releases (seed 7 walk). Judge any real-time constant on the GPU, and report the frame rate of every headless run next to it. Instead: Do not tune a time-based gate from a headless run. Check it on the GPU, or count frames instead of seconds.
