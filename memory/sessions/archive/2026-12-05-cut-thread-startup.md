# Cut thread startup reading and tokens (5 Dec 2026)

## Made
- **Measured the startup read** (bytes of the files every thread had to read before its first change):
  CLAUDE.md 5,296, docs/INDEX.md 5,807, PITFALLS.md 21,672, docs/WORKFLOW.md 12,792, docs/kb/INDEX.md 6,746. Total 52,313.
- **After:** the always-read set is four files, 30,846 bytes: CLAUDE.md 5,264, docs/INDEX.md 5,960, PITFALLS.md 8,045,
  docs/WORKFLOW.md 11,577. That is 41% less, about 21 KB or roughly 5,000 tokens per thread start. docs/kb/INDEX.md is no
  longer read at start; its row's file is read on demand.
- **docs/INDEX.md**: now the start page and area map. Each row names the 2 to 4 files for that area, the decisions keyword,
  and the check before merge.
- **docs/pitfalls/**: area pitfalls moved out of PITFALLS.md: `build-and-run.md`, `worldgen.md`,
  `engine-world-lod-player.md`, `look-and-rendering.md`, `items-and-recipes.md`. PITFALLS.md keeps the index, Code, and
  Repo and parallel threads. Each bullet moved as written; the only text changed was its file reference. A bullet that
  named a section now names its file.
- **docs/WORKFLOW.md**: kept the numbered sections (links from other files still work). Section 8 gained a lane table:
  which folders each lane owns and which shared files need a small-edit note. Section 1 asks a thread to name its lane.
  Section 6 says archive happens after two days. Screenshot and machine detail moved to
  `docs/workflow/screenshots-and-machines.md`; the one-time update-rule setup moved to `docs/workflow/update-rule-setup.md`.
- **Session logs:** the 139 logs dated 1 to 4 Dec 2026 moved to `memory/sessions/archive/` (rename only). Links to them were
  rewritten in the repo, except the frozen `memory/archive/DECISIONS.md` and `memory/archive/SESSION_LOG.md`. The top level now has 34 logs
  (5 Dec); `tools/memory_index.sh sessions` still searches both folders.
- **CLAUDE.md**: the "Before you change anything, read" list is shorter, and points at docs/INDEX.md for the rows.
  `memory/PROJECT_INSTRUCTIONS.md` was overwritten with it, since the README says the two must stay identical. The old copy
  had already drifted at line 11.
- **Decision:** `memory/decisions/2026/2026-12-05-startup-reading-budget.md` (Decided).
- Kept every rule: merge rule (ready PR, squash auto-merge), PC rule (`C:\dev\Orvale` stays on main), boundary guard,
  fixed points. No game code changed.

## Verified (and how)
- Byte counts with `wc -c` on the files above, before (`git show origin/main:<file>`) and after.
- `tools/memory_index.sh sessions speed-terrain` returns the archived log at its new path.
- Every link to `memory/sessions/2026-12-0[1-4]-` was rewritten to `memory/sessions/archive/`; a grep afterwards finds none
  outside the two frozen files.
- Doc links in `docs/INDEX.md` point to files that exist (checked with `ls`).

## Not verified
- The docs were not read end to end by a fresh thread, so I have not measured how often a thread now misses a file it
  needs. The area rows are my judgement of what each area needs.
- CI: this is a docs-only PR, so CI skips the app builds and checks only the boundary guard and the required jobs.
  Nothing was built or run.

## Next
- After a few threads have used the new start path, check whether any area row is missing a file they had to open, and add it.
- Archive the 5 Dec logs in the next docs-only PR, once they are older than two days.
- If docs/WORKFLOW.md still feels long, move section 4's REST details into `docs/workflow/`.
