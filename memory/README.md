# Memory folder: what is where

Read this first. It says which files are live, which are frozen, and which repeat another file.

| File or folder | Status | What it is | Read it when |
| --- | --- | --- | --- |
| `../CLAUDE.md` (repo root) | Live, source of truth | Rules for every Claude thread: read order, fixed points, how changes land | Always, first |
| `PITFALLS.md` (repo root) | Live | Mistakes already made, one or two lines each | Always, second |
| `decisions/` | Live | One file per decision, `<YYYY-MM-DD>-<slug>.md`, with a status line | Read every file |
| `sessions/` | Live | One file per working session, `<YYYY-MM-DD>-<slug>.md` (Made, Verified, Not verified, Next) | Read the newest, and any that the docs name |
| `HANDOFF.md` | Live, overlaps `CLAUDE.md` | Where the numbers and online artifacts are, how a session goes | When you need a constant's location |
| `PROJECT_MEMORY.md` | Live, overlaps `CLAUDE.md` | One-page summary of the project | Skim only |
| `PROJECT_INSTRUCTIONS.md` | **Duplicate of `CLAUDE.md`.** Pasted into the Claude project. Keep the two in step, or retire one (Nathan's call) | Project instructions text | Only to update the Claude project |
| `DECISIONS.md` | **Frozen.** Do not append | Decisions before one-file-per-decision | History only |
| `SESSION_LOG.md` | **Frozen.** Do not append | Session logs before one-file-per-session | History only |

Environment variables, capture presets and bench tools are in `../docs/REFERENCE.md`, not here.

Rules that keep this folder merge-friendly:

- Add a new file for each session and each decision, in the same PR as the change. Never edit a shared log.
- A file's status line (Decided, Temporary, Planned, Superseded) is the only thing that changes on an old decision.
  Write a new decision file that supersedes it rather than rewriting history.
- Audit and planning output lives in `docs/` (for example `docs/AUDIT_2026-11.md`), not here.
