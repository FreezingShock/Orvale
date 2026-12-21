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

- **Game build needs ALSA headers on Linux.** orvale_game and orvale_launcher failed in alsa-sys until libasound2-dev was installed; the no-default-features route only covers terrane_app. Instead: Install libasound2-dev (and libxkbcommon-x11-0 and mesa-vulkan-drivers to capture under xvfb-run), or check terrane_app alone with --no-default-features.
- **`Cargo.lock` can list more than one version of a crate.** Optional dependencies get locked even when nothing builds them.
  Check what is built with `cargo tree -p terrane_app -i wgpu` (must show 30.0.2 only), not with the lock.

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
- **Headless keybinds check hangs.** docs/workflow/input-scripts/keybinds_rebind_check.input stops after forward_unbound on origin/main too (9 Dec), with no report, until the timeout. Not caused by a feature branch. Instead: Do not read a hang as a PR failure. Check the same script on main first, then tell the owner of the script. The script has no quit line, so add quit to a temp copy when you need a report.
- **Reused quiet.sh label hides the real log.** Two runs used the same label, so the log file was the older run. A pass looked like a fail and the test error was missed behind a tail -2. Instead: Give each run its own label, or read the command's own output with grep for '^error' and '^test result'.
- **egui-wgpu must match the wgpu major, and egui 0.36 is the first that uses wgpu 30.** Checking the crates.io index showed egui-wgpu 0.33 and 0.34 use wgpu 27 and 29, and 0.36 to 0.38 use wgpu 30. So wgpu 30 cannot be bumped alone. egui 0.31 to 0.38 is a large API change (Context::run became run_ui, RendererOptions, RawInput modifiers, MouseWheel phase and source). Instead: Before bumping wgpu, read each egui-wgpu version's wgpu requirement from the crates.io index (https://index.crates.io). Plan the wgpu and egui bump as one branch, and count compile errors per crate first.
- **Linux game build needs ALSA headers.** cargo build -p orvale_game failed in alsa-sys (pkg-config alsa missing). --no-default-features did not avoid it, because orvale_game still pulls alsa-sys. Instead: Install libasound2-dev and pkg-config first. Headless captures also need libxkbcommon-x11-0, or terrane_app panics at start (Linux, Xvfb).
- **A lab script needs its lab variable.** door_double passed locally with TERRANE_DOOR_LAB=1 but failed all aim checks on the PC, where the check never set it. Instead: Put '# env: NAME=VALUE' header lines in the script; scripts/gpu_check.ps1 sets them for that run.

- **Build script watched .git refs.** build.rs rerun-if on HEAD and refs made every commit relink the game: a docs-only rebuild took 3.2 s (debug, container, measured 9 Dec). Instead: Watch only files the binary embeds (data/updates.tsv). Read git state at run time. After the change a git-ref-only rebuild took 0.19 s.

- **Bare fetch in a single-branch clone.** A plain git fetch updated no remote-tracking ref, so the launcher said up to date while 86 commits behind (fixed #665). Checked 9 Dec. Instead: Fetch with the explicit refspec +refs/heads/main:refs/remotes/origin/main.

- **Stills kept old art after a change.** The panorama bake was reused because only the file's presence was checked (bake.txt was added, 9 Dec). Instead: Bump BAKE_REV in orvale_launcher panorama.rs whenever the bake's look changes. Not yet seen on a PC: verify the new stills on the PC run.

- **Headless launcher capture.** The launcher panicked on 'libxkbcommon-x11.so could not be loaded' under Xvfb until the packages were installed, and the launcher has no capture preset. Instead: Run tools/setup_linux.sh first, then LIBGL_ALWAYS_SOFTWARE=1 xvfb-run, XDG_CONFIG_HOME pointing at a scratch folder (seeds history.tsv and notes.tsv), and xdotool mousemove then click to open a sheet, then import -window root. Seen on Linux software GL only, not on the PC.
- **cargo fmt --all rewrites other threads' files.** Running cargo fmt --all on a branch also reformatted crates/terrane_core/src/tree.rs, which main had left unformatted, and the diff grew by a file nobody asked for. Instead: Run cargo fmt on your own files (rustfmt <file>) or revert unrelated files with git checkout before you commit.

- **A benchmark shares the card with the launcher's own game runs.** The launcher bakes its panorama pictures by running the game headless at start. A graphics test during a bake would have measured both. The test now waits on panorama::BAKING. Instead: Before timing the game from the launcher, check for other game runs the launcher started (panorama bake, a play in progress).

- **egui Id::new is deprecated in the launcher's eframe.** Id::new warns in eframe 0.37 and the launcher uses Id::unique everywhere. Warnings do not fail CI, so it only shows in the build log. Instead: Use egui::Id::unique(("name", key)) for ids in the launcher.

- **rustfmt on new code fails the lint check.** A new Rust change passed the build and the headless runs, then the lint job failed on rustfmt line wrapping. Instead: Run cargo fmt --all -- --check before pushing, and run cargo fmt on the files you changed.

- **Scripted flights need frame waits on lavapipe.** The HUD drag spring caps dt at 1/30 s, and lavapipe draws 1-2 fps, so wait_ms 2500 left a talisman ghost mid-flight and its target slot looked empty (talisman_pouch.input, 11 Dec). Instead: Wait in frames (wait 45) before checking or shooting a landed drag; hold ShiftLeft a few frames past mouse up for a shift-click.

## Moved from PITFALLS.md (11 Dec 2026, audit phase 5a)

- **Long builds outlast the 120 s shell limit.** Run `cargo build` in the background and poll its log. Never pipe it into
  `tail` while it runs, or the log stays empty until it ends.
- **Prove a bench can see the change.** `regionbench` printed the same byte counts before and after the u8 to u16 block id
  change, so it does not measure entry width. Run a size bench on the pre-change and post-change commits and confirm the
  numbers differ before you trust it.
- **One run of a bench is not a comparison.** Load and memory run once each were within noise but not measured. Run each
  bench at least three times per side and report the spread.

## Moved from the core file (13 Dec 2026)

- **A timing without its machine is not a result.** Write the core count, the seed and whether it was measured or read
  next to every number. The 4-core cloud box says nothing about thread counts above 4; use callgrind instruction counts
  there, and the PC for anything timed or visual.
- **Linux builds do not compile platform-gated code.** An import used only under `cfg(target_os = "macos")` looked unused on
  Linux; removing it broke `app-macos` (#734). Grep for `cfg(` blocks before you delete an item.
- **wgpu is pinned to 30 with egui 0.38** (#785, 9 Dec). Check with `cargo tree -p terrane_app -i wgpu`.

- **Bench the binary you changed.** A bench built from the wrong package gave identical Ir three times (13 Dec, water thread): bench is built by -p terrane_core --bins, not -p orvale_game. Instead: Rebuild with the package that owns the bench binary and check its mtime before trusting a before/after.

- **cargo fmt on a whole crate.** A crate-wide cargo fmt reformatted files another thread owned and they rode into my PR, then conflicted. Instead: Format only your files (rustfmt <file>) or check git status before committing.

- **Cloud app builds need apt packages.** terrane_app failed with alsa not found in the cloud container. Instead: Run apt-get update, then install libasound2-dev libxkbcommon-x11-0 mesa-vulkan-drivers xvfb.
