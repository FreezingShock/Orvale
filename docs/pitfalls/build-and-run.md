# Pitfalls: build and run

Read when you build, run or capture the game or the launcher. The always-read rules are in `PITFALLS.md`.

- **`cargo build -p terrane_app` builds only the library, not the game.** The game exe `terrane_app.exe` is the binary of
  `orvale_game`. Build `-p orvale_game -p orvale_launcher` (what CI and `update_and_run` run) to get it. Captures need it.
- **`terrane_app` needs `libasound2-dev` on Linux with default features (sound, since #231 and the footstep PR).** The
  Linux containers and CI-like checks without ALSA fail in `alsa-sys`. Use `cargo check -p terrane_app --no-default-features`
  (or `cargo test --no-default-features`) there: the game then runs silent with no audio library.
- **A fresh Linux container has an empty apt index.** Run `sudo apt-get update` before `apt-get install libasound2-dev`,
  or apt reports "Unable to locate package".
- **A Linux container needs ALSA headers for `terrane_app` tests.** `cargo test -p terrane_app` fails in `alsa-sys`
  without `libasound2-dev`, `pkg-config` and `libudev-dev`. Install them with `apt-get`, after `apt-get update`.
- **`scripts/run.bat` ends in `pause`.** An automated run waits forever. Set `TERRANE_NOPAUSE=1` first
  (`set TERRANE_NOPAUSE=1 && run.bat` in cmd, `$env:TERRANE_NOPAUSE=1; .\run.bat` in PowerShell).
- **`scripts/run.bat` used `>/dev/null`**, which cmd treats as a real path and wrote a stray `C:\dev\null` file.
  Fixed to `>nul`. Batch files use `nul`, never `/dev/null`.
- **The app is a window that keeps running.** To check it yourself, start it in the background, wait,
  screenshot, then close it. Do not block a turn on it.
- **`build_log.txt` is overwritten each run** and is not committed. Read it right after a failed build.
- **The world generator is slow unoptimized.** `terrane_core` is built at opt-level 3 even in dev. Use
  `--release` for tests and runs anyway.
- **CI cannot see the screen.** Green CI means it compiles and `terrane_core` tests pass, nothing more.
  Say "not seen running" unless someone actually looked.
- **The launcher has no console on Windows.** Its errors do not print. It shows them in its own window, and
  the build's output is in `build_log.txt`. Run `scripts/update_and_run.bat` from a terminal to see the messages.
- **Linux test container needs two packages to see a window**: `libxkbcommon-x11-0` (or the launcher panics on
  start) and `mesa-vulkan-drivers` (or the game fails at surface creation). Run under `xvfb-run` and take the
  shot with `import -window root`. Software Vulkan is not the PC's GPU, so judge looks only roughly.
- **`xvfb-run` can drop the app's stderr when called directly.** Wrap it: `xvfb-run -a sh -c "app 7 2>file"`. Otherwise `TERRANE_GPU_TIME` prints nothing, and the run looks silent rather than broken.
- **`Cargo.lock` lists wgpu 30 next to wgpu 24.** Optional dependencies get locked even when nothing builds them.
  Check what is built with `cargo tree -p terrane_app -i wgpu` (must show 24.0.5 only), not with the lock.

- **The game binary also needs ALSA headers on Linux.** The no-default-features note covers terrane_app only. cargo build -p orvale_game still failed in alsa-sys until libasound2-dev and pkg-config were installed. Instead: On a Linux container run: apt-get install -y libasound2-dev pkg-config, then cargo build --release -p orvale_game --locked. Then run captures under xvfb-run with libxkbcommon-x11-0 and mesa-vulkan-drivers.

- **Linux game build needs ALSA headers; headless capture needs X11 libs.** orvale_game failed in alsa-sys with no pkg-config. --no-default-features on orvale_game does not turn audio off (terrane_app defaults it on). Capture then panicked on libxkbcommon-x11. Checked on the cloud box. Instead: Install libasound2-dev and pkg-config first. For Xvfb capture also install libxkbcommon-x11-0, libxkbcommon0, mesa-vulkan-drivers and libgl1 (sudo apt-get install).

- **Headless capture needs more system packages.** xvfb-run capture failed on missing libxkbcommon-x11 after installing only libasound2-dev and mesa-vulkan-drivers. A capture also needs the seed's own camera poses; plant presets are seed 7 positions and show sky on seed 6947. Instead: Install xvfb, mesa-vulkan-drivers, libasound2-dev, libxkbcommon-x11-0 and libxkbcommon0 before a capture. Write seed-specific poses before comparing another seed.

- **Fresh apt index before the Xvfb packages.** apt-get install of libxkbcommon-x11-0 failed with 'Unable to locate package' on a fresh image (launcher capture, 8 Dec 2026). Instead: Run apt-get update first, then install libxkbcommon-x11-0 libxkbcommon0 mesa-vulkan-drivers libvulkan1.

- **A terrane_app build does not relink the game.** cargo build -p terrane_app builds the library only. The game binary is the orvale_game package's terrane_app bin, so captures ran a stale binary for an hour. Instead: Build the game with cargo build --release -p orvale_game --locked before any capture, and check the binary's timestamp.

- **Linux needs the ALSA headers before cargo check.** A fresh container failed cargo check on alsa-sys: libasound2-dev was missing and apt had no package list. Instead: Run sh tools/setup_linux.sh first, as docs/WORKFLOW.md says. It runs apt-get update before installing.

- **Linux build needs libasound2-dev first.** A fresh Linux box fails the release build in alsa-sys (pkg-config cannot find alsa). Instead: Install libasound2-dev, libxkbcommon-x11-0, libwayland-dev, pkg-config, mesa-vulkan-drivers and xvfb before cargo build. Checked on a fresh box, 8 Dec: build then passes.

- **Build the game binary with -p orvale_game.** The binary terrane_app lives in package orvale_game; cargo build -p terrane_app printed Finished but left the old binary, so three captures showed stale code and a debug print never ran. Instead: Build with cargo build --release -p orvale_game --locked, and check target/release/terrane_app's timestamp before trusting a capture.

- **Fresh container needs ALSA headers first.** cargo build of orvale_game failed in alsa-sys (pkg-config: alsa not found) on a new container. Instead: Run sh tools/setup_linux.sh before the first build (WORKFLOW section 2).

- **Headless frame waits drift on slow boxes.** Headless runs cost about 0.8 s a frame on this box, so a wait of N frames is not a fixed time. Keybinds and creative checks failed some steps at different points in two runs (9 Dec). Instead: After opening a menu, use wait_ms (wall clock), not wait N. Compare a failing run against clean main before blaming the branch.

- **Panorama sets are reused by milestone only.** The launcher kept baked carousel stills with the season panel because complete() only checked the files and the milestone, so a recipe change never reached a machine that had a set. Instead: Stamp each baked set with a recipe revision (bake.txt, BAKE_REV) and count a set complete only when the stamp matches.

- **Untagged builds show the Cargo milestone.** A build with no tag fell back to Cargo.toml 0.2.0, which read as the current release (badge fixed in #680). Instead: Show dev plus the hash when no tag is reachable. Keep the milestone only for code that needs it.

- **Bare fetch does not update origin/main.** In a single-branch clone, git fetch origin main leaves origin/main missing or stale, so the updater said Up to date 86 commits behind (fixed in #665). Instead: Fetch with an explicit refspec: +refs/heads/main:refs/remotes/origin/main.

- **Headless launcher clicks need xdotool.** Icon and sheet captures of the launcher could not be taken with import alone (no clicks). Instead: apt-get install xdotool under xvfb-run, then xdotool mousemove and click, then import -window root.
