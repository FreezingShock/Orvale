# 2026-12-16 Conjure HUD button
## Made
- Sixth bottom-right HUD button "Conjure": Sweep glyph E023 in Dark Purple (`glyphs::face_hue`), key hint follows the rebound Gateway key (H). Plates shrank 44 to 38 so the row still clears the XP panel at 1280 wide.
- Click latches the Hemwheel as if H were held (`GatewayState::latched`, grabs the mouse); pressing H and letting go picks, Esc/menus cancel.
- Script docs/workflow/input-scripts/conjure_button.input; shots in /mnt/project-files/conjure-button/.
## Verified
- cargo check, release build, headless (lavapipe) run: button shows, click opens the wheel.
## Not verified
- Real GPU look; plate size 38 and glyph in the smaller well; tooltip "Conjure" (this row has no hover tips, so the label is not shown anywhere yet).
## Next
- Nate to judge the smaller plates; add hover tip if wanted.
