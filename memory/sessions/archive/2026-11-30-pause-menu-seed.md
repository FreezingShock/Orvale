# 2026-11-30: pause menu (Esc), seed switching (F6 / F7), in-game text on egui (thread `claude/project-thread-e4ayi3`)

## Made
- `crates/terrane_ui/` (new, engine-generic): `Ui` wraps egui 0.31.1, egui-winit 0.31.1 and egui-wgpu 0.31.1 over the
  frame. `run` takes the frame's input and the app's egui code; `paint` draws into the frame's encoder in its own pass
  that loads the frame and has no depth buffer. The crate has no game text or names.
- `crates/terrane_app/src/menu.rs` (new): the pause menu. Main page: Resume, Settings, Change seed, Save and quit, with
  the cairn mark and the tagline from `orvale::theme`. Settings page: render distance, detail levels, field of view,
  V-sync, fullscreen, mouse sensitivity (writes the shared settings file). Seed page: a text field (number or words,
  blank for random), Use this seed, Random seed, Back. Fonts and colours are Marcellus / Spectral and the Farcairn tokens.
- `crates/terrane_app/src/seed.rs` (new): `from_text` (whole numbers are the seed; other text is hashed with FNV-1a;
  blank is random) and `random` (clock, counter, splitmix64 step). Tests included.
- `crates/terrane_app/src/main.rs`: Esc opens the menu (Esc again closes it, or steps back a page); F6 starts a new
  world with a random seed; F7 opens the seed page; V toggles V-sync and saves. While the menu is open, movement and
  mouse look stop, and clicks go to the menu. `set_seed` stops the old world thread (it flushes its edits), starts a
  new one, puts the camera on that seed's plaza and clears the chunks on screen. `apply_settings` sends a new view
  distance to the world thread (`Cmd::View`), applies V-sync and fullscreen and saves the file. Worker startup is
  in `start_world`. Debug title already shows the seed.
- `crates/terrane_app/src/water.rs`: `clear()` for a seed change (one method, small shared-file change).
- `crates/terrane_app/src/capture.rs`: the `pause_menu` preset (same pose as `spawn`) opens the menu in capture mode.
- `README.md`: controls for the menu and seed keys.
- Decision: `memory/decisions/2026/2026-11-30-in-game-text-egui.md`.

## Verified
- `cargo test --release -p terrane_core`: all pass.
- `cargo test -p terrane_app` (debug): 17 pass, including the new seed tests.
- `cargo build --release -p terrane_app`: builds (Linux). `cargo tree -p terrane_app -i wgpu`: wgpu 24.0.5 only.
- `cargo fmt --all` applied.
- Linux, Xvfb with software Vulkan (mesa), so the look is only roughly judged:
  - `TERRANE_CAPTURE=preset:pause_menu,spawn`: `pause_menu.png` shows the menu over the dimmed world, with the cairn
    mark, Marcellus title and Spectral labels. `spawn.png` has no menu.
  - Keys sent with xdotool to the running game: F6 changes the seed in the title (seed 7 to a random number, world
    regenerates, no crash). F7, typing 42, Enter: seed 42, the seed page closes. Esc opens the menu.
  - Settings page: Settings opens; V-sync checkbox toggled; Done returns to the main page. The settings file was
    written with `vsync = false`.
  - Save and quit: the process exits with code 0 and no panic.

## Not verified
- Not on the PC or a Mac, and no GPU in the cloud. Windows and macOS builds are checked by CI on the PR only.
- Render distance dragged in the settings page did not change the value in the test (the drag missed the slider).
  `Cmd::View` is not seen working in a run.
- Seed switching is checked by key presses and the title, not by walking around the new world.
- The look of the menu on the PC's GPU (text sharpness, scaling at other resolutions) is not seen. Needs a PC capture.

## Next
- PC capture of the `pause_menu` preset (ask the coordinator) and a check that the text is sharp and the layout fits.
- Move the launcher to egui 0.31 so it shares `terrane_ui` and the look (its own PR).
- Title screen: reuse `terrane_ui` and `menu::apply_look`; "Save and quit" goes to the title once that exists.
