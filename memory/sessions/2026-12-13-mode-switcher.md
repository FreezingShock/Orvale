# Mode switcher overhaul, 13 Dec 2026
## Made
New mode glyphs (E048-E04A), glyph-card picker, number/arrow/Shift+G/Enter/wheel controls, G button in the HUD row. Script docs/workflow/input-scripts/mode_switcher.input.
## Verified (and how)
core tests and the switcher unit tests pass. Ran the script headless (Xvfb, lavapipe): shots in /mnt/project-files/mode-switcher/ show the picker, the hop, Enter applying Adventure and the button changing glyph.
## Not verified
Real GPU look and feel (hop timing, glass), Mac build (CI), shift-wheel on a trackpad, spectator exit with the button hidden (the key still works).
## Next
Nate's eye on the glyph shapes (heart vs banner vs ghost). Click-to-pick on cards when the cursor is free.
