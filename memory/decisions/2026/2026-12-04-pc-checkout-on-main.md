# The PC's Orvale checkout stays on main; threads work in worktrees

Status: Decided

**Decided** (4 Dec 2026).

`C:\dev\Orvale` on Nathan's PC is the capture station's checkout. It stays on `main`, and the capture station runs
the presets from it after each merge. A thread that works on the PC uses its own git worktree (for example
`C:\dev\orvale-<slug>`) and never switches the branch of the main checkout.

**Why:** switching the branch of the capture checkout changes what the presets and `scripts/update_and_run.bat` test, so the
captures stop matching `main`.

**Applies to:** every thread with PC access. Written into `CLAUDE.md`, `docs/WORKFLOW.md` (Machines) and `PITFALLS.md`.
