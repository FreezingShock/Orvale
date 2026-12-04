# Session: world save failures surfaced (4 Dec 2026)

Thread: "Fix silent save failures" (coordinator relay, 18:24Z: save items after #267). Branch `claude/save-quit-failures`.

## Made

- A failed world save is no longer silent. `worker.rs` sends `Msg::SaveFailed` on every failed attempt (the 30-second
  timer, the Save button, Quit, a seed change) and `Msg::SaveRecovered` once when a save writes again. The changes stay
  in memory after a failure, so the next attempt writes them.
- The app shows one toast, "World not saved", with the reason in the chat, and says it tries again every 30 seconds.
  It does not repeat the toast on each retry. When a save writes again it says "World saved again".
- Quit (window close and "Save and quit") now waits for the world to save. If the save fails, the window stays open
  and the toast says so. Quitting again closes the game without saving, after a "Closing without saving" notice, so a
  read-only or full disk cannot trap the player.
- A seed change waits for the old world to save. If that fails, the seed does not change, so no edit is dropped.
- The Save button in the pause menu reports a failure the same way. Its success is still silent, as before.
- The world thread no longer exits on a failed quit save; the `Cmd::Save` command now answers with the result.

## Verified

- `cargo check -p orvale_game` (Linux container): clean.
- `cargo fmt --all -- --check`: clean.
- `cargo clippy -p terrane_app -p orvale_game`: no new warnings in the changed code (two existing ones in `frame.rs`
  and `worker.rs` are on lines this change does not touch).

## Not verified

- The failure path has not run. No test makes the store fail (a full or read-only saves folder), so the toast, the
  quit refusal and the recovery message were checked by reading the code only.
- Nothing was run on Windows or macOS, and no screenshot was taken. The toast uses the existing toast drawing.
- The second-quit path (close without saving) has not run either.
- The 10-second wait on Quit and on a seed change is untested under a slow disk.

## Next

- Coarse-LOD edits are on their own branch (`claude/coarse-edits`), with their own bench numbers.
- PC check: make a save fail on purpose (a read-only saves folder), press Quit, check the toast and that the window
  stays open. Then make the folder writable and check "World saved again".
