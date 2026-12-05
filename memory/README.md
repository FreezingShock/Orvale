# Memory folder: what is where

Read this first. It says which files are live, which are frozen, and how to find the few that matter. The rules for
reading are in `docs/INDEX.md`. The overview of the project is in `CLAUDE.md`.

| File or folder | Status | What it is | Read it when |
| --- | --- | --- | --- |
| `../CLAUDE.md` (repo root) | Live, source of truth | Rules for every Claude thread: read order, fixed points, how changes land | Always, first |
| `../docs/INDEX.md` | Live | Crate map, the area table, and the commands to find decisions and sessions | Always, second |
| `../PITFALLS.md` (repo root) | Live | Mistakes already made, one or two lines each, with an index by area | **Code** and **Repo and parallel threads**, and the area file its index names |
| `decisions/<year>/` | Live. One file per decision, `<YYYY-MM-DD>-<slug>.md`, with a `Status:` line | What was decided, and why | Find them with `tools/memory_index.sh decisions <keyword>`, then read those |
| `sessions/` | Live. One file per session, `<YYYY-MM-DD>-<slug>.md` (Made, Verified, Not verified, Next) | What a session changed and what it left open | Find them with `tools/memory_index.sh sessions <keyword>` |
| `sessions/archive/` | Live history. Sessions before 4 Dec 2026 | Older session logs, moved here, not edited | Only when the index points there |
| `PROJECT_INSTRUCTIONS.md` | Copy of `CLAUDE.md`, kept identical | The text to paste into the Claude project's instructions | Only to update the Claude project |
| `archive/DECISIONS.md` | **Frozen.** Do not append | Decisions before one-file-per-decision | History only |
| `archive/SESSION_LOG.md` | **Frozen.** Do not append | Session logs before one-file-per-session | History only |

Environment variables, capture presets, bench tools and the numbers table (where each constant lives) are in
`../docs/REFERENCE.md`. The summary files `HANDOFF.md` and `PROJECT_MEMORY.md` were retired on 4 Dec 2026: their
still-true parts moved to `docs/REFERENCE.md` and `CLAUDE.md`, and their status lines were out of date.

Rules that keep this folder merge-friendly:

- Add a new file for each session and each decision, in the same PR as the change. Never edit a shared log.
- A decision's `Status:` line (Decided, Temporary, Planned, Superseded) is the only thing that changes on an old decision.
  Write a new decision file that supersedes it rather than rewriting history.
- Do not keep a list of "current state" in this folder. It goes stale in a day. Session logs say what changed, and the
  coordinator holds the priorities.
- Audit and planning output lives in `docs/` (for example `docs/audits/AUDIT_2026-11.md`), not here.
