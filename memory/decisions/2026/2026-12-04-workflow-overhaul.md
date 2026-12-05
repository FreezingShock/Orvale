# Workflow docs: a read map, a search tool, and archived session logs

Status: Decided

**Decided** (4 Dec 2026, thread "Overhaul the thread workflow docs", at Nathan's request).

**What**

- A thread reads `CLAUDE.md`, the **Repo and parallel threads** section and its area's section of `PITFALLS.md`, and
  `docs/WORKFLOW.md`. Then it reads only the row of `docs/INDEX.md` that matches its task.
- Decisions and sessions are found by keyword with `tools/memory_index.sh decisions <keyword>` and
  `tools/memory_index.sh sessions <keyword>`. Nobody reads the whole folder.
- This supersedes the reading rule in `2026-11-30-one-file-per-log.md` ("read every file in `memory/decisions/` and the
  newest file in `memory/sessions/`"). The rule that each entry gets its own file still stands.
- Session logs from before 4 Dec 2026 move to `memory/sessions/archive/`. The move is a rename only, with the links to them
  fixed. New logs stay at the top level. Older top-level logs are moved in a docs-only PR about once a week.
- `memory/HANDOFF.md` and `memory/PROJECT_MEMORY.md` are retired. Their still-true parts moved to `docs/REFERENCE.md` (the
  numbers table and the online artifacts). Their status sections were out of date.
- `memory/PROJECT_INSTRUCTIONS.md` is a copy of `CLAUDE.md`, kept identical. It is the text to paste into the Claude project.
- Open PRs stay ready for review with squash auto-merge on at once (`2026-12-04-ready-prs-auto-merge.md`). Cloud sessions use
  the REST routes for that, written out in `docs/WORKFLOW.md`, section 4.
- Nothing in `memory/` holds a list of current state. Priorities come from the coordinator and the Next section of each
  area's session log.

**Why**

- The old read list named every decision file and "the newest" session file. There were 183 session files, 92 of them
  dated 4 Dec, so "the newest" was ambiguous, and the list sent a new thread through far more files than its area needs.
- `CLAUDE.md` said the engine-game break was "not fixed yet" with a count (67 uses in 25 files, the village in
  `terrane_core`). The 4 Dec split had already moved the village and the plant rules, so the text was wrong.
- The two summary files carried a state snapshot from 4 Dec that was already behind `main`.

**How to apply**

- Start a thread at `docs/INDEX.md`. When you add a decision or a session, use the same file name rules and keep the
  status line current.
- Do not write counts or "current state" into a doc. Point to the live source (`KNOWN_BREAKS` in
  `crates/terrane_core/tests/boundaries.rs`, `git log origin/main`).
- Once a week, move session logs older than the current week into `memory/sessions/archive/` in a docs-only PR.
