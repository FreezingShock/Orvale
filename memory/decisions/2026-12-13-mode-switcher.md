# Game mode switcher overhaul (13 Dec 2026)
Status: accepted (Nate asked; look picked by Claude, not yet seen on a real GPU)

- Each mode has a glyph in its colour: Survival heart E048 (red), Creative sparkle E064 (light purple), Adventure banner E049 (yellow), Spectator ghost E04A (aqua). `glyphs::mode_code(key)`; colours in `face_hue`. Source in tools/glyphs/new_glyphs.g7.
- Picker: glyph cards (4 pt cells on the chosen card, 3 on the others), mode-colour wash on the chosen card, number in the corner, "Current" tag on the active mode, countdown bar in the mode's colour, hop on each move. Countdown 1.3 s.
- Keys while open: G next, Shift+G back, 1-4 pick, arrows and mouse wheel step, Enter or Space apply now, Esc cancel.
- HUD: a fifth bottom-right button (G) showing the current mode's glyph. The row shrank from 52 to 44 point plates (gap 8) so five fit without covering the XP panel beside the hotbar.
