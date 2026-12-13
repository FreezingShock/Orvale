# Creative menu: All tab empty on first open (7 Dec 2026)

## Made
- Cause: the grid's turn tween (`Hud::creative_turn`) starts at 0. Only a tab click, a search change or `switch_tab` started it, so on first open (E) the grid drew at opacity 0. The title still said "142 items".
- Fix: `Hud::open_creative` poses the turn at 0 and starts it when the window was closed. Opening while already open does not restart it.
- Unit test `opening_the_creative_window_turns_its_grid_in` in `crates/terrane_app/src/hud/mod.rs`.
- Input script `docs/workflow/input-scripts/creative_first_open.input`, listed in `scripted-input.md`.

## Verified (and how)
- Before the fix, the script on main `99c3f12` passed its checks, and the shot showed the title "142 items" over an empty grid.
- After the fix, the same script shows the items on first open. Screenshots: `/mnt/project-files/creative-menu/first_open_before_fix.png` and `first_open_after_fix.png`.
- `creative_menu.input` still passes all 6 checks after the fix.
- `cargo test --release -p terrane_app`: 222 passed, 4 ignored. `cargo fmt --check` clean. Headless run under xvfb-run, Linux, software renderer.

## Not verified
- The new unit test was not run against the unfixed code. It fails on the reasoning above, but I did not see that run.
- Not run on Windows or Mac, or on a GPU. The turn is a 2D egui change, so a PC look after merge is still worth one glance.
- `terrane_core` tests were not re-run, since no core file changed.
- No dedicated capture preset was added. The first-open check is the scripted run, not a capture, because capture presets pose the turn to 1 and hide the bug.

## Next
- Nate to look at the first open on the PC or Mac after merge: the grid should turn in with the window.
