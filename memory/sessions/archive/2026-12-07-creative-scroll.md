# Creative menu scroll speed and grid padding (7 Dec 2026)

## Made
- Item grid wheel/trackpad scroll: one row per wheel notch (egui raw delta, 50 points per row), leftover distance carried between frames so trackpad swipes add up. The old code stepped one row for every frame with a smoothed delta, so one notch scrolled several rows. Logic in `wheel_step` (orvale_game, creative.rs), with 3 unit tests.
- Grid panel: equal 20-point padding left and right of the slots, 12-point padding above and below. The scrollbar sits in the right padding, so the slots stay centred whether or not it shows.
- Rarity outline: left alone (Nate, 7 Dec: it already matches items).

## Verified (and how)
- `cargo check` and `cargo test --release` for orvale_game (11 + 3 new wheel tests) and terrane_core (328 passed), on Linux.
- Scripted run under xvfb (`TERRANE_INPUT`, cheats on via XDG_CONFIG_HOME): before (main) and after (branch) screenshots of the creative All tab, saved to /mnt/project-files/creative-scroll/.

## Not verified
- Scroll speed in a real window: the scripted runner sends scroll to the app directly and skips egui, so the wheel path was checked by unit tests of the arithmetic only, not by a live wheel.
- Visual balance of the padding was checked by code geometry and by eye on the Linux capture only. Nate should look on the PC (Windows and Mac build not run here).
- GPU-only look: not checked.

## Next
- Nate checks wheel and trackpad speed on the PC; tune POINTS_PER_ROW (50) if a notch still feels fast or slow.
- Rarity outline rework, later, outside this PR.

## Later the same day (7 Dec, PC feedback)
- Root cause: egui 0.31 spreads a wheel notch (40 points for a line) over several frames in `smooth_scroll_delta`, and the old grid read that, so one notch moved several rows and kept moving. The grid now reads the raw events by unit: a mouse notch is exactly one row, trackpad distance needs 120 points per row (`terrane_app::menu::scroll`), and the grid snaps to its row instead of easing.
- Shared scroll module `terrane_app::menu::scroll`: `wheel_rows`, `step_wheel` (tested), and `bar`, a bevelled sharp-plate scrollbar that drags, and jumps on a click on the track, with hover and press states. The creative grid uses it.
- Not moved to the shared module yet: the Pack craft list (`hud/craft.rs`, the Pack thread owns it), the options and versions lists (egui ScrollArea), and the launcher. Each still uses its old scroll.
- Tests: `terrane_app` 238 passed, 1 failed (`the_pack_clears_the_hotbar_at_common_sizes`, already failing on main, #564). `orvale_game` 14 passed.
- Not verified: a live wheel and drag. The scripted runner sends scroll straight to the app and skips egui, so the wheel and bar are checked by unit tests of the arithmetic and by one still capture.

## Options and Updates lists (7 Dec, same PR)
- `terrane_app::menu::scroll::area` wraps an egui ScrollArea with its own wheel and drag off (`enable_scrolling(false)`), so the shared wheel and the bevelled bar drive it. The options tabs and the Updates list use it. The launcher is not moved: it does not depend on terrane_app, and the module would pull the game UI into it. Moving the module into terrane_ui is the next step.
- Captures: `options_scroll_after.png` and `versions_scroll_after.png` in /mnt/project-files/creative-menu/ (still captures; wheel and drag not run live).

## Centred panel (7 Dec, late)
- The scrollbar moved out of the grid panel into its own gutter, 10 points from the panel. The panel is centred in the window with equal padding either side of the slots (20 points), and the tabs, search, hotbar and footer sit on the same panel width. Before, the bar sat in the right padding and pushed the grid visually off centre.
- Captures: centred_before.png and centred_after.png in /mnt/project-files/creative-menu/ (1280x720 only: input runs use a fixed window; there is no creative capture preset for another size).
