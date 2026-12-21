# Pull requests, merges and logs (full steps)

Moved out of `docs/WORKFLOW.md` on 11 Dec 2026 to keep the always-read start files short. The short rules are in WORKFLOW.md; this is the detail.

## A. Commit, push and open the PR

1. Write the session log and any decision file first (section 6), so the PR is complete when it opens.
2. If a player would notice the change, add a `## Player notes` section to the PR body: one `- ` bullet per change, in plain words
   ("Doors open faster."). The launcher's update feed shows those lines; without them it tidies the PR title.
   Commit with a message that says what changed and why. Check `git status` for secrets and captures.
3. `git push -u origin <branch>`. Retry network errors up to four times with backoff.
4. Open the PR **ready for review, not as a draft**, and turn on squash auto-merge in the same step. Required checks:
   `core-tests`, `app-windows` (`app-macos` runs on `main` after the merge). The up-to-date rule is off, so a PR may merge on checks run against an earlier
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


## B. After merge

- GitHub deletes the head branch on merge. If a cloud session's delete is refused by the proxy, leave it and say so.
- A bug found after merge gets a follow-up PR from a fresh `origin/main`. Never push to the merged branch.
- Orvale Codex: if the merged PR touched `crates/orvale_core`, `tools/codex` or `docs/game/LORE.md`
  (items, blocks, armour, stats, glyphs, models, lore), run `tools/codex/update.sh /mnt/project-files/codex`. It checks
  the paths first and exits 3 in a second when nothing changed (no build); exit 0 means it rebuilt, so republish
  `/mnt/project-files/codex/index.html` to the Codex artifact (slug in `tools/codex/README.md`). No timed runs (Nathan, 11 Dec).
- Website: the same changes, and new releases, reach `site/` through `tools/site/update.sh` (`tools/site/README.md`).
- Run the retrospective (five questions, about five minutes): `docs/workflow/retro.md`. Lessons go in with `tools/lesson.sh`.
- Hand back to the coordinator: PR link, one line on what to look at on which machine, the screenshots. Nathan's PC runs
  `scripts/update_and_run.bat`, then Nathan says what he saw.


## C. Logs

Each PR adds its own files. Nothing shared is appended to, except through the helpers.

- **Session:** `memory/sessions/<YYYY-MM-DD>-<slug>.md`: **Made**, **Verified** (and how), **Not verified**, **Next**, **Lessons**.
  Next is what the next thread for this area reads.
- **Decision:** `memory/decisions/<YYYY-MM-DD>-<slug>.md` with a title and a `Status:` line (Decided, Temporary, Planned or
  Superseded). Change an old decision by writing a new file and setting the old file's status to Superseded.
- **Frozen, never edit:** `memory/archive/DECISIONS.md`, `memory/archive/SESSION_LOG.md`.
- **Archive:** older sessions move to `memory/sessions/archive/` in a docs-only PR (rename only; fix the links).


## D. Up to date with main

The branch rule "require up to date before merging" is off (Nathan, 9 Dec 2026). Auto-merge lands a PR once its required
checks pass, even if `main` moved after they started. The workflow that merged `main` into open PRs was removed. `main`
runs `CI` on every push, so a merge that breaks `main` shows red there. Fix it with a follow-up PR from a fresh
`origin/main`. Details and the reasons: `docs/audits/2026-12-09-ci-and-build.md`.

