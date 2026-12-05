# Start error file: the game records its crash, the launcher shows it

## Made
- `orvale/src/start_error.rs` (new): the game's panic hook writes the panic's reason and place to `last_error.txt` in the
  settings folder, then runs the old hook. A normal quit removes the file (`clear`). The launcher reads the file once and
  deletes it (`take_from`).
- `orvale_game/src/main.rs`: installs the hook before the window starts, and clears the file after a normal return.
- `orvale_launcher/src/main.rs`: on start, shows any leftover reason as the error line (`leftover_error`). It also keeps the
  game's process handle when Play starts the game with the launcher open, and checks its exit each frame
  (`check_game_exit`). A non-zero exit shows the recorded reason, or the exit status when there is none.
- Coordinator's design, kept as asked: panic hook for every panic, exit-code check, leftover file shown and cleared on next start.
- Known gap: with "close on play" on, the launcher is closed and a second launcher waits for the game. That second launcher
  cannot read the game's exit code, so it relies on the leftover file. A crash still shows on the next start.

## Verified
- `cargo test --release -p orvale --lib start_error`: 3 pass, including a real panic on a worker thread through the installed hook,
  which writes the file in the settings folder.
- `cargo test -p orvale -p orvale_launcher` pass; `cargo build --release -p orvale_game -p orvale_launcher --locked` builds.

## Not verified
- A real GPU-start failure was not reproduced: `WGPU_BACKEND=dx12` on Linux did not stop the game, so it ran until killed.
- The launcher's error line was not seen on screen. It uses the existing error line, which may not fit a long reason.
- Windows and macOS not built here. The file path follows `settings::config_dir` (APPDATA on Windows).

## Next
- On the PC: force a start failure (rename a driver or set `WGPU_BACKEND` to an API the PC lacks) and check the launcher
  shows the reason, then the next start shows nothing.
