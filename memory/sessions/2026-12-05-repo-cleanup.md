# Repo folder cleanup (5 Dec 2026)

Coordinator's six items, approved by Nate. One PR, no items split out.

## Made

1. **Deleted `backups/app_v1/`** (old `main.rs` and `shader.wgsl`). Git history has them. Removed the rows that named it in `README.md`, `docs/INDEX.md`, `docs/REFERENCE.md`, `docs/kb/tooling/ci-tools-and-env.md`. Historical notes in `docs/game/ORVALE_LOOK.md` now say it was removed.
2. **Audits moved to `docs/audits/`**: the five `AUDIT_*.md` files. Links to them now point there. Their bodies are unchanged, so old text that names `crates/orvale` or `-p orvale` still reads as it was on its date.
3. **Scripts moved to `scripts/`**: `run.bat`, `update_and_run.bat`, `update_and_run.sh`, `update_and_run.command`. Still at the top: `Orvale.vbs`, `Orvale.command`.
   - `scripts/update_and_run.sh` now does `cd "$(dirname "$0")/.."`, so `ROOT` is still the repo root and `build_log.txt`, `launcher.building` and `target/` stay where they were.
   - `scripts/update_and_run.bat` sets `ROOT` to the normalised parent of its folder and uses `%ROOT%` in place of `%~dp0` everywhere.
   - `scripts/run.bat` does `cd /d "%~dp0.."`.
   - `Orvale.vbs` runs `scripts\update_and_run.bat`. `Orvale.command` runs `./scripts/update_and_run.sh`. `scripts/update_and_run.command` still works because it runs from its own folder.
   - `crates/orvale_launcher/src/process.rs` `relaunch` runs `root/scripts/update_and_run.sh`.
   - `tools/make_shortcut.ps1` is unchanged: it finds the root from its own folder.
4. **Memory**: `memory/DECISIONS.md` and `memory/SESSION_LOG.md` moved to `memory/archive/`. All 103 decision files moved to `memory/decisions/2026/`. `tools/memory_index.sh` needed no change, because its `find` already searches subfolders. `memory/README.md` and `.gitattributes` now point to the new paths. Path references across the repo were rewritten, including in old logs, so the links still resolve.
5. **Crate renamed `orvale` to `orvale_core`**: directory, package name, `Cargo.toml` members and path deps, the `audio` feature (`orvale_core/playback`), all `use orvale::` and `orvale::` paths, `-p orvale` in CI and docs, and `Cargo.lock`. Two names stayed on purpose: the `"orvale"` config folder name in `settings.rs`, and `GAME_WORD` in `boundaries.rs`. Historical session and decision bodies keep their old crate names.
6. **Small leftovers**: `brand/Mosswick.dc.html` removed. Its title is "Mosswick brand board", an old name, and nothing referenced it. `maps/world_map_seed7.png` moved to `docs/world_map_seed7.png`, and the empty `maps/` folder removed.

## Verified (and how)

- `cargo test -p terrane_core --test boundaries`: passes. The KNOWN_BREAKS list is unchanged, and no engine file gained a break.
- `cargo test --release -p terrane_core -p orvale_core -p orvale_launcher`: all test binaries pass (run on Linux here, with ALSA headers installed).
- `cargo build --release -p orvale_game -p orvale_launcher`: builds on Linux.
- `sh -n` passes on `scripts/update_and_run.sh`, `scripts/update_and_run.command` and `Orvale.command`.
- `tools/memory_index.sh decisions` and `sessions` list the moved files.

## Not verified

- The Windows `.bat` and `.vbs` paths were not run. This container has no cmd or wscript. The PC run of `update_and_run.bat` after merge is the check (Nate's PC, then the coordinator).
- The Mac double-click path was not run.
- CI on Windows and macOS: not seen yet.

## Next

- After merge, the PC needs one run of `scripts\update_and_run.bat` from `C:\dev\Orvale`. Its shortcut still points at `Orvale.vbs`, so no shortcut change is needed.
- Older docs still say `run.bat` where they mean `scripts/run.bat` in plain prose (not in backticks). Fix when next touched.
