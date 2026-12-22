# Build and run

Read when you build or run the game, set up a box, or touch `Cargo.toml`. Rules for every change are in `CLAUDE.md`.

## How to work here

- Run builds through `tools/quiet.sh <label> <command>`, one label per run.
- Fresh Linux box: `sh tools/setup_linux.sh`. Check a change compiles with `cargo check -q`; build release only to run it.
- Timing or speed work: `docs/pitfalls/timing.md`.

## Pitfalls

- **A fresh Linux box cannot build or capture until it is set up.** ALSA headers, X11 and Vulkan libraries and the apt index are all missing (`alsa-sys` or `libxkbcommon-x11` errors). Run `sh tools/setup_linux.sh` first. `--no-default-features` silences audio for `terrane_app` only; the game binary still needs ALSA.
- **`cargo build -p terrane_app` builds only the library.** The game is the `terrane_app` binary of `orvale_game`, so captures ran stale code. Build `-p orvale_game -p orvale_launcher` and check the binary's timestamp before trusting a capture.
- **`Cargo.lock` can list more than one version of a crate.** Optional dependencies get locked even when unbuilt. Check what is built with `cargo tree -p terrane_app -i wgpu` (30 only).
- **`scripts/run.bat` ends in `pause`.** An automated run waits forever. Set `TERRANE_NOPAUSE=1` first
  (`set TERRANE_NOPAUSE=1 && run.bat` in cmd, `$env:TERRANE_NOPAUSE=1; .\run.bat` in PowerShell).
- **`scripts/run.bat` used `>/dev/null`**, which cmd treats as a real path and wrote a stray `C:\dev\null` file.
  Fixed to `>nul`. Batch files use `nul`, never `/dev/null`.
- **The app is a window that keeps running.** To check it yourself, start it in the background, wait,
  screenshot, then close it. Do not block a turn on it.
- **`build_log.txt` is overwritten each run** and is not committed. Read it right after a failed build.
- **The launcher has no console on Windows.** Its errors do not print. It shows them in its own window, and
  the build's output is in `build_log.txt`. Run `scripts/update_and_run.bat` from a terminal to see the messages.
- **CI cannot see the screen.** Green CI means it compiles and `terrane_core` tests pass, nothing more.
  Say "not seen running" unless someone actually looked.
- **`xvfb-run` can drop the app's stderr when called directly.** Wrap it: `xvfb-run -a sh -c "app 7 2>file"`. Otherwise `TERRANE_GPU_TIME` prints nothing, and the run looks silent rather than broken.
- **egui-wgpu must match the wgpu major, and egui 0.36 is the first that uses wgpu 30.** Checking the crates.io index showed egui-wgpu 0.33 and 0.34 use wgpu 27 and 29, and 0.36 to 0.38 use wgpu 30. So wgpu 30 cannot be bumped alone. egui 0.31 to 0.38 is a large API change (Context::run became run_ui, RendererOptions, RawInput modifiers, MouseWheel phase and source). Instead: Before bumping wgpu, read each egui-wgpu version's wgpu requirement from the crates.io index (https://index.crates.io). Plan the wgpu and egui bump as one branch, and count compile errors per crate first.
- **A lab script needs its lab variable.** door_double passed locally with TERRANE_DOOR_LAB=1 but failed all aim checks on the PC, where the check never set it. Instead: Put '# env: NAME=VALUE' header lines in the script; scripts/gpu_check.ps1 sets them for that run.
- **Long builds outlast the 120 s shell limit.** Run `cargo build` in the background and poll its log. Never pipe it into
  `tail` while it runs, or the log stays empty until it ends.
- **Linux builds do not compile platform-gated code.** An import used only under `cfg(target_os = "macos")` looked unused on
  Linux; removing it broke `app-macos` (#734). Grep for `cfg(` blocks before you delete an item.
- **Reused quiet.sh label hides the real log.** Two runs used the same label, so the log file was the older run. A pass looked like a fail and the test error was missed behind a tail -2. Instead: Give each run its own label, or read the command's own output with grep for '^error' and '^test result'.
- **glam 0.34 moved the matrix helpers and does not normalise look-to.** Bumping glam from 0.29 to 0.34 broke Mat4::perspective_rh, orthographic_rh, look_at_rh and look_to_rh. The new look_to_mat4 takes a direction that is not normalised, so a non-unit view direction gives a skewed camera (max element diff 0.2 in a check). The new perspective and orthographic are the same numbers as before (diff 1.2e-7). Instead: Call glam::camera::rh::proj::directx (depth 0 to 1, what wgpu needs) and glam::camera::rh::view. Pass dir.normalize() to look_to_mat4. Compare old and new matrices in a scratch crate before you merge.
- **Check the Mac target from Linux.** A UI object built on a scoped thread compiled on Linux and Windows but not macOS, which only runs after merge. Instead: rustup target add aarch64-apple-darwin, then cargo check --target aarch64-apple-darwin --no-default-features.
