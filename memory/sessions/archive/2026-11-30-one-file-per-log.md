# 2026-11-30: one file per session and per decision (thread `ci-speed`)

## Made
- `memory/sessions/` and `memory/decisions/`: new folders. Each session and each decision gets its own file.
- `memory/archive/SESSION_LOG.md` and `memory/archive/DECISIONS.md` are frozen history. Nothing is appended to them after this.
- `CLAUDE.md`, `docs/WORKFLOW.md`, `memory/PROJECT_INSTRUCTIONS.md`, `memory/HANDOFF.md`: read-first lists and log steps
  point to the new folders.
- `docs/GITHUB_SETUP.md`: the memory-log section records the switch and why.
- Decision: `memory/decisions/2026/2026-11-30-one-file-per-log.md`.

## Verified
- Grep for `SESSION_LOG` and `DECISIONS` across the repo: every remaining reference is to frozen history or to the
  decisions table, and none asks a thread to append.

## Not verified
- Not yet tested on a real PR. The first thread PR after this merges is the test: it should add one file and not go dirty.
- The Claude project's own instructions (set in the app, not in the repo) still name `memory/archive/SESSION_LOG.md`. Nathan
  needs to paste the updated `memory/PROJECT_INSTRUCTIONS.md` into the project settings.

## Next
1. Nathan updates the Claude project instructions from `memory/PROJECT_INSTRUCTIONS.md`.
2. Watch the next few PRs for dirty states on the log files.
