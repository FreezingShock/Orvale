# Session: pixel number font (8 Dec 2026)

## Made
- Pixelify Sans is the number face (hotbar counts, health and mana bar values, item tooltip stat amounts). Names stay in Spectral.
- Departure Mono, VT323 and the test selector were removed from the bundle. `TERRANE_NUMBER_FONT=spectral` restores the old face for before-and-after checks.
- `look::paint_digits` draws numbers with each digit on a fixed advance, centred on the row. Used for stack counts, bar labels and the counter. The bar label was previously measured in the number face but drawn in Spectral; fixed.
- Tooltip amounts use number face at LINE_SIZE + 1 (16 px). They are a layout job, so they are not fixed-advance.

## Verified (and how)
- `cargo build --release -p orvale_game --locked` on Linux (xvfb, software GL): passes.
- Headless captures `hud_hotbar` and `hud_tip_stats` at 1280x720, read at 1x and 3x crops.
- Font licences: Pixelify Sans is OFL 1.1 (`assets/fonts/OFL-PixelifySans.txt`).

## Not verified
- GPU look on Nate's PC, Windows and Mac builds.
- Tooltip amounts sit slightly high against the Spectral names in the row; not fixed.
- Pixelify's "3" reads close to "8" at this size in the tooltip.

## Next
- Nate reviews the after shots. If he wants stricter column alignment in the tooltip, convert amount segments to the fixed-advance painter.
