# Workflow overhaul: read map, search tool, archived logs, stale docs fixed

## Made

- **`docs/INDEX.md`** (new): the start-here page. Read every time: CLAUDE.md, the PITFALLS section for your area plus
  Repo and parallel threads, and WORKFLOW.md. Then a crate map (current, after the engine-game split), an area table
  (docs to read, decisions by keyword, what to run before merge), and what is frozen.
- **`docs/WORKFLOW.md`** rewritten as the sequence: start, build and test (a table by what changed), screenshots, commit
  and PR, after merge, logs, machines and worktrees, parallel threads. Corrected: the build command is now CI's
  (`-p orvale_game -p orvale_launcher`, since `-p terrane_app` builds only the library); `core-tests` also runs `orvale`;
  cloud sessions use the REST routes for PR create and auto-merge; a check step after turning auto-merge on; the rule that a
  fix after a merge goes in a follow-up PR; the worktree rule for `scripts/update_and_run.bat`.
- **`CLAUDE.md`**: the read list is short and points at `docs/INDEX.md`. The "Known breaks" paragraph is rewritten: it
  points to `KNOWN_BREAKS` instead of a count (the old text said the village was still in `terrane_core` and "67 uses"; both
  had moved). "How changes land" is shorter and points at WORKFLOW. "How to work with Nathan" is now in the file (it was
  only in the project copy). Fixed points are unchanged.
- **`memory/PROJECT_INSTRUCTIONS.md`**: now an identical copy of `CLAUDE.md`.
- **`tools/memory_index.sh`** (new): `decisions [keyword]` and `sessions [keyword]`, one line per file, keyword matched on
  name or content, sessions newest first with the archive included. Plain sh, so it runs on the Mac, Linux and Git Bash.
- **Archive:** 91 session logs dated before 4 Dec 2026 moved to `memory/sessions/archive/` (`git mv`, no content change).
  Links to them in `CLAUDE.md`, `PITFALLS.md`, `docs/REFERENCE.md`, `docs/game/GAME.md`, `docs/game/FOLIAGE.md`,
  `docs/audits/AUDIT_2026-11.md`, `docs/GITHUB_SETUP.md` and the decision files were rewritten to the archive path.
- **Retired:** `memory/HANDOFF.md` and `memory/PROJECT_MEMORY.md` (their status was stale). The numbers table and the online
  artifacts moved to `docs/REFERENCE.md`, where the paths were checked against the code.
- **`docs/REFERENCE.md`**: last-checked line updated to `c9f59b6`; a "Where the numbers are" section (checked paths); the
  `digest` bench binary; the tools section; the build row for CI's command; the boundary test row.
- **`PITFALLS.md`**: an index of sections at the top. Stale entry fixed: "the engine imports the game in two places" became
  the current state (27 files in `KNOWN_BREAKS`; village and plant rules moved). The tree and chunk-cache bullets were in the
  Repo section; moved to Worldgen. New entries: the `cargo build -p terrane_app` library-only trap; the boundary guard;
  a fix after an early merge; `lib.rs`/`main.rs`/`mod.rs` conflicts; a refused branch delete from a cloud session; what
  `scripts/update_and_run.bat` does (switches to main, skips the build only with a stamp) and where to run it. wgpu pin note
  points at `Cargo.toml` as the live source.
- **`docs/GITHUB_SETUP.md`**: day-to-day commands use `origin/main`, add the check command, and point cloud sessions at the
  REST routes.
- **Stale docs corrected:** `docs/game/VILLAGE.md` (village code is in `crates/orvale`), `docs/game/HEARTHBOOK.md` (hub is
  in `crates/orvale_game`), `docs/engine/APP_STRUCTURE.md` (banner: the module map predates the split; threads and frame
  order still current).
- **`memory/README.md`**: rewritten to match the above.
- **`README.md`**: pointer to `memory/archive/DECISIONS.md` (frozen) now points at the orvale-look decision file.
- **Decision:** `memory/decisions/2026/2026-12-04-workflow-overhaul.md`. It supersedes the reading rule in
  `2026-11-30-one-file-per-log.md`.

## Verified

- Checked the claims in the new docs against the tree at `origin/main` `c9f59b6`: CI job names and commands in `ci.yml`;
  the `orvale_game` binary name (`[[bin]] name = "terrane_app"`); `terrane_app` as a library; the updater's stamp check in
  `scripts/update_and_run.bat` and its `git switch main`; the existence of `boundaries.rs`, `KNOWN_BREAKS` (27 entries),
  `village.rs` gone from `terrane_core`, `crates/orvale/src/village.rs` present; the numbers table paths (`Settings::default`,
  `SHADOW_SIZE`, `SHADOW_REACH`, `SUN`, `FOG_DENSITY` in `atmosphere.wgsl`, `LAMP_REACH`, `base_height`, `column_with`,
  `grass_for`, `UNIQUE`, `landmark_block`, `MAX_REACH`, `MAX_HEIGHT`, `choose`, `CS`, `DEFAULT_KEYS`, `SLOTS`, `break_seconds`,
  `crack_stage`, `digest`).
- Ran `tools/memory_index.sh decisions` and `sessions` (with and without a keyword, and a bad argument). Output and exit codes
  as expected: 82 decisions, 183 sessions (92 top level, 91 archived).
- Link check over every `memory/sessions/` and `memory/decisions/` path cited in the repo: all exist after the move.
- Link check over `crates/`, `docs/`, `tools/` and `brand/` paths cited in docs: the remaining missing paths are in history
  files (`docs/audits/AUDIT_2026-11.md`, old logs) or in planning text that says a file was "built differently" (`leaves.rs`), or
  point at a doc not yet written: `docs/game/STAT_GEAR_LOOP.md` is cited by `crates/orvale/src/gameplay/data.rs` and
  `mod.rs`, and does not exist. Flagged, not fixed here (code comment, not docs).
- `cargo test -p terrane_core --test boundaries` (cloud container, debug profile): passed, exit 0. No Rust changed, so the guard list is unchanged.

## Not verified

- No Rust code changed, so no build of the game was run and no capture presets were run. Nothing here was seen running.
- `docs/engine/` and `docs/game/` were not re-audited line by line beyond the paths above. Their status lines and
  "checked against" dates are unchanged except where noted.
- `docs/REFERENCE.md`'s environment-variable and capture-preset tables were not re-checked against the read sites.
- `memory/PROJECT_INSTRUCTIONS.md` is the copy the Claude project uses. Whether the project's own instructions are updated
  is Nathan's call; they were not changed from here.
- The branch-delete refusal comes from the coordinator's note. It was not reproduced here. The pitfall says "can be refused", not "is refused".

## Next

- Nathan: paste `memory/PROJECT_INSTRUCTIONS.md` into the Claude project if the project should carry the new rules, or
  point the project at `CLAUDE.md`. Decide whether `docs/audits/AUDIT_2026-11.md` stays as history.
- Engine thread (S2): when `terrane_app` drops its `orvale` dependency, update the module map in
  `docs/engine/APP_STRUCTURE.md` and remove the banner. Remove entries from `KNOWN_BREAKS` as files move.
- Write `docs/game/STAT_GEAR_LOOP.md` or change the two code comments that cite it.
- Move session logs older than this week into `memory/sessions/archive/` in a docs-only PR once a week.
