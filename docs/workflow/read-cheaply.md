# Reading and running cheaply

Every token a thread reads or prints is paid again on every turn it stays open. This page is how to spend fewer. It is
read on demand (the start page does not link it as required reading). Rules that matter most are first.

## Reading code

1. **Grep before you read.** Find the name first, then read only the lines around it:
   ```sh
   grep -rn "fn break_block" crates/ | head -20
   ```
2. **Use the module map, not the folders.** `docs/kb/MODULE_MAP.md` names the key file and entry point for each area.
   Open the one `docs/kb/` file your area row names. Do not list whole crates.
3. **Read a range.** A big file: open the part you need with an offset and limit, for example 120 lines around the match.
   Read a whole file only when you will edit most of it.
4. **Do not re-read a file you have already read in this thread.** Its content is still in the conversation. Re-read it only
   after another change to it (your own edit excepted: the edit tool checks it).
5. **Skip generated and capture output.** `target/`, `*.png` frames, `framelog_*.txt` and `docs/audits/` are not code.
   Look at a capture PNG only when the change is visual, and only the preset you named.

## Reading memory

- Decisions and sessions: `tools/memory_index.sh decisions <keyword>` and `tools/memory_index.sh sessions <keyword>` list
  one line per file. Open the two or three that match. Never open the whole `memory/decisions/` or `memory/sessions/` folder.
- Older sessions are in `memory/sessions/archive/`; the index command searches them too.

## Build and test output

- Run builds and tests through the quiet runner. It keeps the full log in a file and prints one line when it passes:
  ```sh
  tools/quiet.sh test-core cargo test --release -p terrane_core
  tools/quiet.sh build-game cargo build --release -p orvale_game -p orvale_launcher --locked
  ```
  On failure it prints the error lines and the last 30 lines. Search the log for the rest with `grep -n "error" <log>`.
- Add `--quiet` (`-q`) to cargo commands you run yourself, for example `cargo test -q --release -p orvale_core`.
- Re-run only what failed. Say so in one line, then run the one test by name:
  `cargo test --release -p terrane_core <test_name>`.
- If no file changed since a run passed, do not run it again. Say the earlier result stands.
- Never print a whole log, a whole bench table or a whole capture list into the thread. Grep it for the line you need.

## Cargo build time

- A thread's own machine keeps `target/`. On the PC, put all worktrees on one target folder so dependencies compile once:
  `set CARGO_TARGET_DIR=C:\dev\orvale-target` (PowerShell: `$env:CARGO_TARGET_DIR = "C:\dev\orvale-target"`). Workspace
  crates still rebuild per checkout, but wgpu and the other dependencies are reused.
- Measured on 4 cores, 7 Dec 2026: a cold `cargo check` of the game and launcher took 35 s, and a check after one edited file took 1 s. A cold release build took 159 s, and a release rebuild after one edit took 17 s. Debug builds skip dependency debug info (see `Cargo.toml`).
- A cloud session starts with an empty `target/`, so its first build is a cold one (about 160 s for the game and launcher
  in release on 4 cores). `sccache` was tried on 7 Dec 2026: a second cold build into a different target folder got 0 cache
  hits, so it is not used. Use `cargo check` to confirm code compiles (`docs/WORKFLOW.md`, the table's fast loop).
- Never run `cargo clean` to fix a build. Re-run the one failing command first.

## Context and compaction

- Long threads compact on their own when the context fills. Let it: do not stop a task early to avoid it.
- Keep the stable start of a thread the same: the four start files, then your area rows. Do not paste changing text
  (dates, commit hashes, timings) above them. Put changing facts after the start, where a cache miss costs least.
- Before a long run of tool calls, write a short line of what is still open. A compacted thread then resumes on that line
  instead of re-reading files.
- For a fresh task in the same thread, use `/compact` with a focus line, for example `/compact keep the PR number and the
  failing test name`.

## What costs most (bytes measured 6 Dec 2026; tokens estimated at about 4 bytes each)

- The four start files: about 29.6 KB, roughly 7,000 tokens, read by every thread on every start. Keep them lean.
- A whole capture or bench table pasted into a reply: often more than the start files. Grep it.
- A full `cargo test` log: a few hundred lines per crate. The quiet runner keeps it out of the thread.
