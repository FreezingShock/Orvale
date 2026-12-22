# PRs, CI and docs

Read when you change CI, docs or tools, or a PR will not merge. Rules for every change are in `CLAUDE.md`.

## How to work here

- Steps: `docs/workflow/pr-steps.md`. Before a docs PR: `sh tools/check_drift.sh --strict`.
- Never put `paths-ignore` on the whole CI workflow; skip jobs with `if:`.

## Pitfalls

- **Format only your own files, and check before every push.** A crate-wide `cargo fmt` reformatted other threads' files, and unformatted lines failed the lint job. Run `sh tools/fmt_new.sh`, then `rustfmt <file>` on what it names.
- **Build the PR body in a file.** A body passed as printf inside a command substitution, followed by a jq argument,
  swallowed the jq text into the body (#631). Write the body to a file, build JSON with `python3 json.dumps`, and send it
  with `gh api --input`.
- **Check the brief before you open the PR.** #733 shipped opaque, walkable panes; the brief asked for see-through and a
  collider. List each ask as done or not done in the PR body.
- **Confirm the element before you remove it.** #660 removed the card clock line when Nathan meant the season panel; #665
  restored it. When a request names a label loosely, check a screenshot of the exact element first.
- **Update feed text is player language.** The launcher showed raw PR titles with measurements and paths. Add a
  `## Player notes` section to PRs a player would notice (`docs/WORKFLOW.md`); `patch_notes::plain` tidies the rest.
- **Ready-for-review route is `ready_for_review`.** A guessed route returned 404. Use
  `POST repos/FreezingShock/Orvale/pulls/<n>/ccr/ready_for_review`, then `PUT .../ccr/auto_merge`. A draft refuses auto-merge.
- **Stop on a failed check before you commit.** A trailing `echo` in an `&&` chain let a commit and push run after `cargo
  check` failed. Run the check on its own line, or use `set -e`.
- **Branch each PR from `origin/main`, not from another PR.** Three stacked village PRs (#729, #744, #755): the squash merge of
  the top one made the two below redundant. That includes lesson and docs PRs while a feature PR waits on auto-merge.
- **A local branch can drift from its remote.** A plain push was rejected as non-fast-forward after a checkout lost commits.
  Reset to `origin/<branch>`, check the remote head is an ancestor of `HEAD`, and never force-push.
- **"behind", "blocked" or "dirty" is not stuck.** #662 showed behind while CI ran, then merged. Three PRs sat blocked for
  30 minutes with queued checks; `update-branch` answered 422, already current. Read the check runs on the head SHA first.
  A PR that goes dirty needs `origin/main` merged in (#572); keep both sides when both only added code.
- **A cancelled check needs its reason read before a re-run.** `app-macos` on #516 was cancelled on its first run. Re-run
  once, and say what the cancel reason was.
- **Strict up-to-date plus a busy `main` starves PRs.** On 9 Dec, 27 PRs re-ran CI on every main push (32 runs queued). The
  rule is off now; do not bring back a workflow that merges main into every open PR.
- **The self-hosted runner needs bash on its PATH.** The first `nate-pc` runs failed on a missing pwsh, then a missing bash.
  The runner does not see PATH entries added after it started. Use `shell: powershell` and add Git's bin folder to
  `GITHUB_PATH` (#804).
- **Run `sh tools/check_drift.sh --strict` before a docs or workflow PR.** Removing `update-open-prs.yml` left three docs
  pointing at it (#796), and a new doc used the retired look name; both failed `core-tests`.
- **The drift check does not scan `docs/game` or `docs/engine`.** It checks backticked paths in the start files,
  `docs/workflow`, `docs/pitfalls` and `docs/kb` only. Check paths in other new docs by script.
- **Read main again before you write docs for a shared area.** A tooltip doc said features were missing that #918 had just
  added. Fetch and grep again right before you write a claim.
- **Stale notes name duplicates that are gone.** `PATTERNS.md` said the launcher's `bevel_points` had its own corner list;
  it already called `chamfer_corners`. Grep before acting on a note, and fix the note in the same PR.
- **Retype by compiler errors, not by regex.** A sed over every `u8` on a line changed crack stage, colours, `GRID` and
  `Pick.block`. Change one declaration and follow the errors.
- **A test fixture can contradict its own name.** A spill test passed only because its fixture put the block on the other
  side. Write the expected value by hand from the fixture before you run it.
- **Test-only uses look like dead code.** `OVERLAY_LAYERS` and `rehydrate` are read only by tests, so the normal build warns
  (#737). Mark them `#[cfg(test)]` rather than delete them.
- **A test that counts must assert.** placement.rs counted sand tufts and never asserted the count; when an assert was added it failed, because the counter sat inside a branch no sand tuft takes. Instead: Every counter in a test ends in an assert; check the assert fails when you break the code on purpose.
- **Squash-merged branch replays on rebase.** After #1046 squash-merged, rebasing the follow-up branch onto main replayed the merged commit and conflicted in files that were already on main. Instead: When your branch's PR has squash-merged, restart the branch from origin/main and cherry-pick only the new commits.
- **Push only to the branch your session names.** Five threads pushed to a branch named after their task; the proxy refuses
  branch deletes, so each stray branch stays until Nathan removes it. Name the local branch after the assigned one.
- **A merged PR's branch is gone;** a push to it after the merge lands in no PR.
- **Two green PRs can still break `main` together** (#283 and #286). The up-to-date rule is off (9 Dec), so `main`'s own CI
  is the guard: when it goes red, fix it with a follow-up PR from a fresh `origin/main`.
- **The PC checkout `C:\dev\Orvale` stays on `main`.** It is the capture station. Work in a worktree, for example
  `C:\dev\orvale-<slug>`. `scripts/update_and_run.bat` runs `git switch main` in its own folder, so never run it in a worktree.
- **Never put `paths-ignore` on the whole CI workflow.** A skipped workflow reports no check, so auto-merge waits forever.
  Skip single jobs with `if:` (see `changes` in `ci.yml`).
- **The boundary guard** also fails on a comment (#740 wrote a game word in `hud/hide.rs`).
- **Temporary files in a tracked folder.** Removing a scratch example with rm -rf on crates/orvale_core/examples deleted three committed sound examples, and git add -A carried the deletion into a commit. Instead: Delete only the file you made, and read git status before committing.
- **Split a function in a busy file, then merge main before CI does.** A function cut out of worker.rs took in another PR's new lines on merge and failed to compile (1835). Instead: Right before opening the PR, merge origin/main and rebuild terrane_app.
- **A test can bake in the wrong answer.** A stair underside test expected the same facing the code produced, so the sawtooth ceiling passed. Instead: Write the expected value from the rule or a real reference, not from the code's output.

- **A conflicted PR starts no checks.** A push to a PR that conflicted with main started no run, and it looked like a slow queue. Instead: If no run appears within a minute, merge origin/main and push.
