# Scoreboard: is the workflow getting cheaper, faster and better?

One row per release or per batch of merges. Each row is produced by `sh tools/scoreboard.sh`, measured on a clean
checkout of `main`, and added by the retrospective (`docs/workflow/retro.md`). Compare rows, not claims. The first row is
the baseline; a later row says nothing about the change unless the numbers moved.

| Column | What it measures | How |
| --- | --- | --- |
| Start bytes | Reading every thread does before its first task (CLAUDE.md; rows up to 11 Dec count CLAUDE, INDEX, PITFALLS and WORKFLOW). One area file, at most 9,000 bytes, comes on top | `wc -c` |
| Start files | How many files that reading covers | fixed list in the script |
| Drift problems | Known stale paths, painters, old names, missing Status lines still in the baseline | line count of `docs/workflow/drift-baseline.txt`; falls with each fix |
| Decisions without Status | Decision files that break the rule in `docs/WORKFLOW.md` | `grep '^Status:'` |
| Lesson lines | Lessons written into the pitfall files (each one is a trap that will not be re-learned silently) | lines with `Instead:` |
| Pattern rows | Reusable pieces listed in `docs/kb/PATTERNS.md` | table rows |
| Session logs | Logs in `memory/sessions/` at the top level (older ones are archived) | file count |
| core-tests s | Wall time of the core-tests job on the last green run of `main` (the cost of a merge) | GitHub Actions API |

## What the table cannot show yet

- **Thread token and turn counts.** These are not in the repository, and the thread tools available here do not report
  them. Measure them in the Claude usage page for a few threads before and after a release, and record them in the row's
  note by hand. Until then, start bytes is the only measured cost of a thread's start.
- **Speed of a PR and quality of its first try.** Count PRs that needed a second push for a failing check, and PRs whose
  GPU check differed from the capture. That needs one row per release to show a trend.

## Rows

| Date | main | Start bytes | Start files | Drift problems (baseline) | Decisions without Status | Lesson lines | Pattern rows | Session logs | core-tests s (last green main) |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 2026-12-08 before (main e69e815, measured) | e69e815 | 32729 | 5 | 101 | 26 | 0 | 0 | 153 | not measured |
| 2026-12-08 after (main 571b518, measured) | 571b518 | 25123 | 4 | 4 | 0 | 0 | 36 | 155 | 165 |
| 2026-12-11 after the full audit (main 7ad716a, measured) | 7ad716a | 24491 | 4 | 1 | 0 | 79 | 45 | 142 | 240 |

Notes on the two 8 Dec rows. The "before" row sums five files (the project's old start list, with read-cheaply.md).
The "after" row sums the four start files. Its drift count is 4 after the backlog fix (it was 101, and the first fix
took it to 55 on the new resolver). Lesson lines is 0 on both rows: no retrospective lesson has been written yet. The
first real lessons will show here. The CI time on the "after" row is the core-tests job on the last green run of main.
