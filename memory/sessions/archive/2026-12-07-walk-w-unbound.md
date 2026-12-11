# Walk forward (W) unbound: scripts saved binds to the player's settings

Date: 7 Dec 2026. Thread: "Fix W not moving the player forward". Branch: claude/project-thread-bxb2g6.

## Made
- Root cause of "W does nothing": the scripted-input runs change binds to test them, and `apply_settings` saved the
  result to the player's real `settings.txt` even during a script. `keybinds_rebind_check` unbinds Walk forward and
  checks it, so a failing run left `key_forward = none` in the saved file. With no forward bind, W never walks. Nate's
  settings had W unbound with no action of his own (his words, 7 Dec).
- Fix: `apply_settings` does not save while a capture or script run is going (`App::scripted`, set at start,
  because `script` is taken out while a step runs).
- Second fix, found on the way: `Menu::close` now clears `listening`. A bind waiting for a key (Controls tab) survived
  a close, so the next key press was taken as the bind. Unit test `closing_the_menu_ends_a_bind_that_was_waiting_for_a_key`.
- New script check `expect moved <blocks>` with `mark`: feet distance on the ground since the last mark. `log` now
  prints the feet position.
- Regression script `docs/workflow/input-scripts/move_after_menus.input`: walks W after the chat, the pause menu,
  the Pack, the Hearthbook, the map and the time panel, walking back with S between checks.

## Verified (and how)
- Headless Linux under xvfb with default binds: W moves the player (probe: feet -4 to -2.3 / -3.3 in 120 frames).
- With `key_forward = none` saved: W does nothing, as Nate reported. Reproduced.
- After the fix, `keybinds_rebind_check` leaves the settings file absent (it no longer writes one).
- `move_after_menus.input`: all checks pass (exit 0) on the fixed build.
- `cargo test --release -p orvale_game`: new test passes. `cargo fmt --all -- --check`: clean.

## Not verified
- Nate's PC. Not run there (another thread owns it). The unbind on his PC is inferred: the automatic GPU check runs
  input scripts against his real settings, which is the same mechanism shown here.
- `the_pack_clears_the_hotbar_at_common_sizes` fails on origin/main 9c9b13b too (panel ends 674, hotbar starts 644 at
  1280x720). Not caused by this PR. Not fixed here.
- The other GPU-check failures (`pack_armour_equip`, `workbench_grid_craft`) were not looked at.

## Next
- Nate: Options, Controls, Walk forward, Reset. Restores W. Or edit `key_forward` in `%APPDATA%\Orvale\settings.txt`.
- Decide whether a movement key left unbound should be flagged on load. Not done: it would overwrite a real choice.
- Keep scripts off the real settings file until the test-only config folder exists (TERRANE_CONFIG_DIR, not built).
