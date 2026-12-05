# 2026-11-30: launcher, shared settings and version (thread `claude/project-thread-hwxz1w`)

Made
- `crates/orvale` (new, no graphics, no dependencies): `version` (crate version plus git hash, `+` when dirty, from `build.rs`), `settings` (text file `key = value` in the user config folder; clamped on read; defaults when missing), `theme` (colours from the mockups, cairn mark on an 8 by 8 grid, tagline, bundled Marcellus and Spectral with OFL texts).
- `crates/orvale_launcher` (new): eframe 0.37 with the glow backend. Shows the cairn mark, ORVALE, tagline, version, and three cards: Display (Fullscreen, V-sync, field of view), World (view distance, detail levels), Controls (mouse sensitivity and a key list). Every change saves at once. Play saves, starts `terrane_app` beside the launcher, and closes the launcher. No console on Windows (`windows_subsystem`).
- `terrane_app`: reads the settings at start. View distance and detail levels replace the old constants (6 and 5, so defaults are unchanged). Field of view, mouse sensitivity and fullscreen are applied. Window title and HUD title show the version. Hooks are small; `main.rs` shape otherwise unchanged.
- `Orvale.vbs` (new) runs `scripts/update_and_run.bat` with no window, and shows a message box on failure. `scripts/update_and_run.bat` now builds the launcher and game, then opens the launcher. `scripts/update_and_run.sh` does the same on Mac and Linux.
- CI: `app-windows` and `app-macos` build `orvale_launcher` too; `core-tests` runs `cargo test -p orvale`.
- `.gitattributes`: `.vbs` uses CRLF.

Verified
- `cargo test --release -p terrane_core`: 9 pass. `cargo test --release -p orvale`: 6 pass. `cargo test --release -p terrane_app`: 4 pass.
- `cargo build --release -p terrane_app -p orvale_launcher`: no warnings. `cargo clippy` on the two new crates: no warnings. `cargo fmt --all` applied.
- `cargo tree -p terrane_app -i wgpu`: 24.0.5 only. wgpu 30 appears in `Cargo.lock` as an unbuilt optional dependency.
- Under Xvfb with Mesa (linux, no GPU): launcher window renders, screenshot checked (fonts, palette, cairn, layout). Clicking Play with xdotool: launcher closes, `terrane_app` keeps running.
- Under Xvfb with lavapipe (software Vulkan): `terrane_app` starts and draws the spawn plaza with its cairn and pavilions, with the new settings path.

Not verified
- Not run on Windows or macOS. CI's `app-windows` and `app-macos` are the first check of those builds.
- `Orvale.vbs`, `scripts/update_and_run.bat` and the Windows `start` hand-off are untested. Run them on the PC.
- V-sync is saved but not applied. It waits for the V-sync thread (#11).
- The look on the PC's RTX 3060 Ti is not seen. Software rendering here is only a rough check.
- Launching `orvale_launcher.exe` by double-clicking it inside `target\release` makes the game save relative to that folder. Start it through `Orvale.vbs`.

Not built (next PRs)
1. Title screen: a panorama of the spawn plaza from a random seed, rendered at lower LOD, saved as an image once, loaded on later starts. Needs a decision on in-game text rendering first (see `memory/archive/DECISIONS.md` open items).
2. In-game settings menu that uses the same settings file, with the full list in the mockup (shadows, reach, fog, time of day).
3. HUD and journal theming.

## Later on this branch
- Rebased onto main through #14 and wired the saved V-sync setting into startup (`set_vsync` after the surface is created). The launcher's V-sync box now takes effect.
- Merged main several times as it moved (#15, #18, #19, #20, #22, #23, #25). Conflicts were in `main.rs` (view constants removed; `mod water` kept) and in the shared memory logs (resolved by moving entries into `memory/sessions/` and `memory/decisions/`).
- Enabled auto-merge (squash) once the required checks passed on the rebased commit.

## Next (from Nate, 30 Nov evening)
1. Launcher as the entry point: `Orvale.bat` opens the launcher with no console. The launcher shows an alert when origin/main has new commits, and a one-click Update (pull, rebuild, then restart the launcher, since Windows will not overwrite a running exe) with a progress bar and a confirmation animation. Play is locked while behind origin/main. If origin cannot be reached, Play is allowed on the current build with a notice.
2. First-time onboarding and the fuller themed settings. Only options the game reads.
3. Title screen with the cached spawn panorama.
