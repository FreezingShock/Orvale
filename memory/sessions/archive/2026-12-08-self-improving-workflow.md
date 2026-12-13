# Self-improving workflow: session log (8 Dec 2026)

## Made
- `docs/workflow/retro.md`: five-question post-merge retrospective and where each lesson goes.
- `tools/lesson.sh`: appends one house-style lesson line to the pitfall file for an area.
- `tools/check_drift.sh` and `docs/workflow/drift-baseline.txt`: ratchet for stale paths, second tooltip painters, the old
  name `Farcairn` and decision files without `Status:`. CI runs `--strict` in `core-tests`.
- `docs/kb/PATTERNS.md`: "use the existing X" catalogue for menus, tooltips, motion, look, items, icons, art, engine, process.
- `docs/WORKFLOW.md` cut from 10,681 to 6,826 bytes. `docs/INDEX.md` gained a section pointing to the three tools above.
  `docs/workflow/read-cheaply.md` now holds the cargo timings that WORKFLOW lost.
- Decision: `memory/decisions/2026-12-08-self-improving-workflow.md`.

## Verified (and how)
- Start cost, bytes (`wc -c`): before 32,729 for the five files the project instructions list. After 25,121 for the four
  start files (CLAUDE.md 3,535; docs/INDEX.md 6,812; PITFALLS.md 7,948; docs/WORKFLOW.md 6,826). Estimate at 4 bytes per token.
- `sh tools/check_drift.sh --strict` passes on this branch. A probe file with a new `fn hover_tooltip` made it fail, and the probe was deleted.
- `tools/lesson.sh` tested on a throwaway line in `docs/pitfalls/build-and-run.md`, then reverted.
- Every path and binary named in `docs/kb/PATTERNS.md` was grepped or listed on `main` (702673e).
- `.github/workflows/ci.yml` parsed as YAML (see the PR checks).

## Not verified
- No Rust changed, so no cargo build or test was run here. The CI `core-tests` job on the PR is the first real run of the new step.
- The shell scripts were written for POSIX sh and checked on Linux only. Not run on the Mac or in Git Bash on the PC.
- Nothing was measured for thread quality. The cost number is bytes, not a thread's real token use.

## Next
- Nate to approve the proposed project-instruction text (coordinator applies it). It drops read-cheaply from the start list
  and adds the retrospective step.
- Fix the 68 stale paths, most in `docs/kb/MODULE_MAP.md`, and the 26 decision files with no Status line. Each fix deletes a baseline line.
- Fold the two known duplicate painters into `menu/tooltip.rs`, then delete their baseline lines.
- Replace `Farcairn` in the six files listed in the baseline.
