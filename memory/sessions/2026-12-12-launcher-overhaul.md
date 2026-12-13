# Launcher UI and update overhaul (12 Dec 2026)

Nathan asked for a pass on the launcher: dialogs that let clicks through, an off-centre left column, unreadable
update output, and dialogs that did not match the game. Mockup: https://claude.ai/artifact/V49bCGoxKVxaBBAi47AsJM
(he kept the current styling and wanted progress to stay in the button).

## Made
- Dialogs and their dim sit in egui's Tooltip layer, above the Play button's Foreground layer, so nothing behind an
  open dialog can be clicked.
- Dialogs use the game's raised stone panel (`ui::game_panel`, same shapes as `menu/look.rs` `panel_shapes`) and the
  game's section-title style. They size to their content and stay centred.
- Left column: centred in its band both ways. The cause was the icon row reserving room for its widest open pill,
  which widened every card; cards now take the column width less their margins.
- Update progress: four plain steps (`process::STEPS`) on a stone card above the button, with ticks, a pulsing dot
  on the current step and an estimate of the time left. Raw git and cargo lines are no longer shown; failures say
  what failed in plain words and the full text goes to stderr. Button text has a shade copy so it reads over ember.
- How to play: three groups in two columns, read from the player's own keybinds.
- Update skips `git switch main` when already on main.
- Capture hook `ORVALE_LAUNCHER_DEMO_UPDATE=<step>,<percent>,<seconds>`.

## Verified
- `cargo build` and `cargo test -p orvale_launcher` on Linux. Screenshots under Xvfb (software GL) in
  /mnt/project-files/launcher-overhaul/: home, How to play, Settings, a demo update.
- A click on Play while a dialog is open did not start the game (the dim took the click).

## Not verified
- Windows and Mac look; a real update run end to end; the time-left estimate against a real build.
- RAM: about 140-148 MB RSS under Xvfb with software GL, not comparable to the PC. Pull time not measured.

## Next
- PC run: update timings and RAM before and after. Settings tabs (from the mockup) not built yet.

## Follow-up: Settings tabs
- Settings split into Game, Performance and Updates tabs (game Options style: gold active tab with an ember bar,
  lighter gold hover, gray rest). The dialog keeps one height across tabs. Captures 6_ and 7_ in launcher-overhaul/.
- Pull speed: a shallow fetch was not done. The version label and the update feed read tags and `git log` history,
  which a shallow clone drops. An incremental release build may change runtime speed, so it waits on a PC bench.
