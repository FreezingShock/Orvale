# Session: cut thread token use and boost caching (7 Dec 2026)

## Made
- `tools/quiet.sh <label> <command>`: runs a build or test, keeps the full log in /tmp, prints one line on success and the
  error lines plus the last 30 log lines on failure. Exit code is the command's own.
- `docs/workflow/read-cheaply.md`: grep before read, module map first, no re-reads, quiet runs, memory via the index
  command, what costs most, compaction advice.
- `docs/INDEX.md`: removed the byte counts and the "checked against main at ..." line from the top (they changed on every
  edit and sat in the prefix every thread reads). Added a pointer to the cheap-reading guide.
- `docs/WORKFLOW.md` section 2: the quiet runner is the way to run builds and tests.
- `PITFALLS.md`: shortened the GraphQL and clippy bullets; they duplicated `WORKFLOW.md`, now one line each with a pointer.

## Measured (bytes of the four start files, `CLAUDE.md`, `docs/INDEX.md`, `PITFALLS.md`, `docs/WORKFLOW.md`)
- Before (origin/main 9964f40): 29,613 bytes, about 7,400 tokens at 4 bytes a token.
- After this PR: 29,539 bytes. The trim is small. Most of the start set is rules that must stay. Cache hits depend on the
  prefix being identical between threads, which the removed dated lines now allow.

## Verified (and how)
- `tools/quiet.sh` on a fake passing command (prints `ok`, test-result lines, exit 0) and on a fake failing command
  (prints `FAILED`, error lines, the tail, exit 3). Run on Linux with `sh`. Not run on Windows Git Bash or macOS.
- No Rust changed, so no cargo run was needed for this PR.

## Not verified
- Token counts are estimates (bytes / 4), not API usage numbers. No before and after run in a live thread.
- Cache hit rates are not measured. The API's usage fields would show them; no thread has reported them yet.
- The `/compact` advice in `read-cheaply.md` assumes the thread's client supports that command.

## Measured, not changed (for the coordinator)
- `memory/sessions/` holds 77 log files at the top level (about 139 KB), where the policy says two days. The archive folder
  holds about 477 KB. Threads reach these through `tools/memory_index.sh`, so the size costs nothing unless a thread opens
  the folder. The project memory's prompt is what sends threads into the folders (see the Next section).
- `memory/decisions/` holds 2 top-level files and about 179 KB in total with the `2026/` folder.

## Next
- Nate: replace the project instruction that tells threads to read `memory/decisions` and `memory/sessions` with this
  text (paste it as is):

  > Before you change anything, read CLAUDE.md, docs/INDEX.md, PITFALLS.md and docs/WORKFLOW.md, then
  > docs/workflow/read-cheaply.md. Do not open the memory/decisions or memory/sessions folders. To find decisions and
  > session logs, run `tools/memory_index.sh decisions <keyword>` and `tools/memory_index.sh sessions <keyword>`, then open
  > only the two or three files that match your area.
- Archive the top-level session logs older than two days in a docs-only PR (rename only, fix links with
  `grep -rl 'memory/sessions/<date>'`).
- Measure real cache hits on the next few threads, from the usage numbers, before tuning the prefix again.
