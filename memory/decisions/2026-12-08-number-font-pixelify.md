# Numbers use Pixelify Sans; names stay in Spectral

Status: Decided (thread "Pick a pixel font for numbers", 8 Dec 2026; PR #613, merged 373a4c6; Nate picked the face from the contact sheet).

## Decision
- Pixelify Sans (SIL OFL 1.1, `crates/orvale_core/assets/fonts/PixelifySans-Variable.ttf`) sets numbers only: hotbar counts, health and mana bar values, the counter, and the total column of item tooltip stat rows.
- Names and all other text stay in Spectral.
- Digits in the hotbar, bars and counter sit on a fixed advance (`look::paint_digits`). Tooltip breakdowns keep proportional spacing; only the total column is fixed.
- Departure Mono and VT323 were tested and dropped from the bundle. m6x11 was not reachable from the build sandbox.
- `TERRANE_NUMBER_FONT=spectral` brings back the old face for before-and-after checks.

## Open
- GPU look on the PC is not yet reported.
