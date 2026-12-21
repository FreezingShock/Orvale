# One guide that routes each thread to one area file, and grows with every PR

Status: Decided

Nathan, 21 Dec (voice): one central document that keeps improving itself, every thread adds lessons and pitfalls, start
documents stay small, a thread reads only what its job needs, split by category with each category's pitfalls in it.

- `CLAUDE.md` is that document: a table from kind of work to one file in `docs/pitfalls/`, plus the rules for every change.
- Each area file holds "How to work here" and its traps, at most 9,000 bytes (`tools/check_drift.sh`).
- `PITFALLS.md`, `docs/INDEX.md` and `docs/WORKFLOW.md` are no longer required reading.
- A code PR needs a "Lessons" section in its session log (`tools/check_lessons.sh`, in `core-tests`).
- `tools/lesson.sh` refuses near-copies, lines over 400 characters and full files.
- One PR, one purpose, aiming under about 400 changed lines of code (a choice made here, not Nathan's number).
