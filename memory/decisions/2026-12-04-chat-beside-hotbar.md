# The chat box sits beside the hotbar, never over it

Status: Decided (Nate's screenshot, 4 Dec 2026, on his Mac: the box covered slot 1 and its count)

- The command box rests on the bottom edge to the left of the hotbar, with a 12 point clear gap. It is as wide as the room there is, up to 600 points.
- Where the window leaves less than 300 points beside the hotbar, the box sits above the bar instead.
- The lines and the suggestion list stack above the box at the full chat width. They end at or above the bar's top edge, so they never reach the hotbar, and a suggestion's label and hint keep their row.
- The hotbar's size and lift are shared constants (`hud::BAR_SLOT`, `BAR_GAP`, `BAR_LIFT`, and `hud::hotbar_rect`), so the chat measures against the bar the game draws.
- The box keeps style 2 (sharp bevels, serif, lined border, gold accents). Nothing about its look changed.
- Points, not pixels: layout runs in egui points, so a Mac's Retina screen is covered by its logical size (for example 1440 x 900).
