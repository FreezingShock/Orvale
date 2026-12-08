# Self-improving workflow: retrospective, pattern catalogue, drift ratchet

Status: Decided (thread "Build a self-improving dev workflow", 8 Dec 2026, Nate's request; coordinator relay of the same day).

## Decision
- After every merge, the thread runs a five-question retrospective (`docs/workflow/retro.md`). Lessons go into the file
  the next reader opens, through `tools/lesson.sh`, or into a drift check. Not into a long log.
- Reusable pieces are listed in `docs/kb/PATTERNS.md` ("use the existing X") with the duplicate each one prevents.
- `tools/check_drift.sh` is a ratchet, run in `core-tests` with `--strict`. Known problems sit in
  `docs/workflow/drift-baseline.txt`. A new one fails the PR. Fixing one means deleting its baseline line.
- The mandatory start reading drops `docs/workflow/read-cheaply.md` (it is read on demand). Start cost measured at 8 Dec:
  32,729 bytes before (five files), 25,121 bytes after (four files). About 8.2k tokens down to about 6.3k, estimated at 4 bytes per token.
- Project instructions are not edited by a thread. The proposed text goes to the coordinator for Nate to approve.

## Why
- Repeated painters (tooltip styles), leftover art and rules that drift across files were the pain points named by
  Nate. A ratchet stops new ones without forcing a cleanup of the old ones in one PR.
- Retrospectives in blameless practice ask what in the system allowed a problem, and make the fix durable
  (see `docs/workflow/retro.md` for the sources).

## Found on 8 Dec (not fixed here)
- 68 backticked paths in the docs point at files that do not exist under the names given, most in `docs/kb/MODULE_MAP.md`.
- 26 decision files under `memory/decisions/2026/` have no `Status:` line.
- `Farcairn` still appears in 6 files. The rule is "never in new text".
- Duplicate painters: `orvale_game/src/menu/book.rs` `tooltip` and `terrane_app/src/hud/pack.rs` `bag_tooltip`.
