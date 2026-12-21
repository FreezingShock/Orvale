# Saves safe from one bad file (21 Dec 2026)

## Made
- Backups and recovery for every save file but `time.txt`; table in `docs/game/SAVES.md`.
- World list rebuilt from the folders; new worlds and characters never reuse a folder.
- Dimension travel no longer lets a damaged or newer chest, sign or banner file be replaced by an empty one.
- `worldmap`'s edit check compared one cell that is air anyway, so it always printed LOST THE EDIT and passed. It now
  checks every dug cell and fails the run.

## Verified (and how)
- Before the fix (throwaway folders, 4-core Linux): an emptied `worlds.txt` hid every world and the next new world took
  `world_1`; damaged chest and region files were reported only on stderr. 200 SIGKILLs mid-write and a full 64 KB tmpfs
  lost nothing, before and after.
- `cargo test` for terrane_core, orvale_core, terrane_app, orvale_shell, boundaries. New: `tests/save_recovery.rs`,
  `tests/region_recovery.rs`.
- Scripted run under Xvfb with damaged files: the notice and chat lines show after Play.
- Timing (4 cores, median of 41, two runs each, noisy): player save 0.4 to 1.0 ms before and after; load unchanged; a
  region's first flush of a session (512 chunks) about 0.5 to 0.9 ms more for the copy. `regionbench` unchanged.

## Not verified
- Windows and Mac behaviour (rename over an open file, a real power cut). Not seen on a GPU.
- `orvale_launcher` test `a_game_that_fails_or_logs_nothing...` failed once with "Text file busy" and passed on re-run.

## Next
- A checksum per region batch (a new format, `TRN7`) if silent bit damage ever matters.
