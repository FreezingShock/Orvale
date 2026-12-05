# 2026-12-04: player save format (thread "Save player inventory and state")

## Made
- `crates/orvale/src/save/codec.rs`: the text format (version, CRC-32, body lines), encode and decode, a migration
  chain (empty at version 1), forgiving reads (unknown lines skipped, missing lines defaulted, unknown items dropped
  and named).
- `crates/orvale/src/save/store.rs`: atomic writes with retried renames, one backup (`player.sav.bak`, rotated only
  when the current save reads good), damaged files set aside as `player.sav.damaged-<unix>`.
- `crates/orvale/src/save/mod.rs`: `Snapshot` (seed, mode, pose, profile, grid), `start()` (new / restored / newer /
  damaged, with notes), `Saver` (skips an unchanged player, 30 s autosave timing, remembers a failed write).
- `crates/orvale/src/gameplay/profile.rs`: `press_counts()`, `restore_progress()`. `action.rs`: `Action::key()`,
  `Streak::from_count()`.
- `crates/terrane_app/src/app/mod.rs`: `load_player` on start and on a seed change; `save_player` in `shutdown`
  (Quit, window close), before `set_seed`, on Back to Title; `autosave` in `about_to_wait`. Capture runs load nothing.
- `crates/terrane_app/src/app/sky.rs`: `time.txt` written atomically. `seed.rs`: `last_world.txt` written atomically.
- `crates/terrane_core/src/region.rs`: a region file that exists but fails to read is not rewritten; its edits wait in
  memory and merge back when it reads (`reread`). A cleared chunk leaves a marker so the merge does not bring it back.
- `crates/terrane_core/tests/region_read.rs`: three tests for that.
- `docs/game/SAVES.md`, `memory/decisions/2026/2026-12-04-player-saves.md`.

## Verified
- `cargo test -p orvale`: 251 passed (33 of them new in `save::`).
- `cargo test --release -p terrane_core`: all pass, including `boundaries` and `region_read` (3 new).
- `cargo test -p terrane_app --no-default-features`: 120 passed.
- `cargo check -p terrane_app --no-default-features`: builds. `cargo fmt --all -- --check`: clean.
- Clippy: no new warnings in the new code.

## Not verified
- Not run in the game window. Nothing here has been seen running: the load on start, the pose restore, and the
  autosave have compiled but not been played. Windows rename behaviour is by documentation, not on a PC.
- Not checked on macOS or Windows builds (CI does that).
- Not measured: the save is a few kilobytes and written every 30 s, expected to cost well under a millisecond.

## Not done (next)
- Items on the ground are not saved.
- Block-edit save failures on Quit are still silent (`worker.rs`, `Cmd::Quit` ignores the error). Audit finding 2.
- `RegionStore::flush` rewrites every chunk of a dirty region, not only changed ones (audit finding 3, perf).
- The bag is 27 slots in this checkout (`DEFAULT_SLOTS`); the coordinator's note mentioned 36 from #254, which this
  checkout does not have. The save records the bag size, so either works.
