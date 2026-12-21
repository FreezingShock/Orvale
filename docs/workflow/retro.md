# Post-merge retrospective: the loop that makes the next PR cheaper

Every merge to `main` should leave the repo a little better for the next thread. This page is the step that does it.
It runs once per PR, in the same thread, after the PR is merged or after its GPU check reports. It takes five minutes and
ends in one of four outputs. Most merges need only the first question.

## The five questions

1. **What did I have to look up that a doc should have said?** A path, a command, a flag, a rule. Fix the doc in the
   same thread, in a docs-only PR, and check it with `sh tools/check_drift.sh`.
2. **What went wrong, or nearly did?** Record it with `tools/lesson.sh` (below). One line each.
3. **Did I write something a second time that already exists?** A second painter, a second helper, a copied table.
   Point the next thread at the shared piece in `docs/kb/PATTERNS.md`, and add the piece there if it is missing.
4. **Did a rule have to be said twice to be followed?** If a line in `CLAUDE.md` or `PITFALLS.md` was missed in a PR that
   broke it, the rule is too weak to rely on. Make it a check in `tools/check_drift.sh` or in CI, or leave a note that
   the rule is enforced by hand.
5. **Is the decision still true?** If this PR changed a rule, write a new decision file and set the old one to
   `Status: Superseded`. Do not edit the old file's body.

## Keeping the system itself healthy

The rules above are only as good as the files that hold them. `sh tools/check_drift.sh --strict` runs in CI and guards them:

- A new doc with no row in its folder's index fails, so indexes stay complete.
- A start file (`CLAUDE.md`, `PITFALLS.md`, `docs/INDEX.md`, `docs/WORKFLOW.md`) or a pitfall file over its size budget
  fails. Condense it: merge lines that say the same thing, move detail to the page that owns it, turn a rule into a check.
- A committed save, map dump or cache file fails.

When a mistake gets past this loop twice, change the loop, not only the doc: add or tighten a check, and delete the
sentence the check replaces. A check that raises false alarms gets fixed or removed in the same way.

## Where each lesson goes

| The lesson is | Put it in | Command or file |
| --- | --- | --- |
| A trap in one area of the code | That area's pitfall file | `sh tools/lesson.sh <area> "<title>" "<what>" "<do instead>"` |
| A trap with PRs, branches, CI or docs | `docs/pitfalls/prs-and-ci.md` | `sh tools/lesson.sh repo ...` |
| A trap with egui, menus or input scripts | `docs/pitfalls/menus-and-input.md` | `sh tools/lesson.sh ui ...` |
| A rule broken in two PRs | `PITFALLS.md` core, by hand, replacing the area lines | Question 4; keep the core short (about 8 KB) |
| A reusable piece that now exists twice | `docs/kb/PATTERNS.md`, plus a drift check | Edit the file, then add a check to `tools/check_drift.sh` |
| A doc path that moved | The doc itself | Fix the path in the same PR |
| A choice that changed | `memory/decisions/<date>-<slug>.md` with a `Status:` line | See `docs/WORKFLOW.md`, section 6 |
| What the next thread on this area must do | The session log's **Next** section | `memory/sessions/<date>-<slug>.md` |

Lessons go in the PR that found them, not in a later sweep. A PR that is already merged is not reopened: a fix goes in a
follow-up PR from a fresh `origin/main` (`docs/WORKFLOW.md`, section 5).

## How a lesson is written

- One line, in the house style of the pitfall files: a bold title, what happened, what to do instead.
- Say what you checked. "Digest equal on seeds 7, 2026, 1" is a result. "Should be fine" is not.
- If the lesson comes from something you did not see running (for example a GPU-only bug), say so in the line.

## Why this shape

Blameless postmortems ask what in the system let an error happen, not who made it. Lessons that stay in one person's
head, or in a long log nobody opens, get repeated. A lesson becomes durable when it is in the file the next reader
already opens, or in a check that fails on its own. Sources: Blameless, "Mastering the Blameless Retrospective"
(https://www.youtube.com/watch?v=Ri8_6ona_3Y); Stackbook, "Blameless Postmortem — Pattern Library"
(https://www.stackbook.io/patterns/blameless-postmortem). Claude Code's own guidance is that a rule the model keeps
missing belongs in a hook or a check, not in a longer instruction (https://code.claude.com/docs/en/best-practices).
