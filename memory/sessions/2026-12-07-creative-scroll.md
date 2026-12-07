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
