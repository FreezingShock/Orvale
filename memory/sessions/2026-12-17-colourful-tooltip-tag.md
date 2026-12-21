# 2026-12-17 COLORFUL tooltip tag

## Made
- Removed the Sleep, Made from and Colours sections from beds, wool and carpets (`tip_blocks::bedding` keeps only the bed's "Needs two free cells" hint).
- `tip_blocks::dye_rgb` / `kind::dye_colour`: a dyed bed, wool, carpet, banner or dye is "coloured".
- `orvale_game/src/hud_tip_colourful.rs`: COLORFUL header pill, a rainbow drifting on the inner line and across the letters (hue = position + UI clock, no stored state, requests a repaint while shown). The preview tile takes the item colour (fill, outline, inner line); the plate outline stays the rarity's.
- Capture presets `hud_tip_colourful` (red bed), `hud_tip_colourful_carpet`. Shots in /mnt/project-files/colourful-tag/.

## Verified
- `cargo test -p orvale_core tip` passes; release build; Linux lavapipe captures look right (one frame each).

## Not verified
- Motion on a real GPU, and its cost. Only still frames were seen. Stained glass and concrete do not exist yet, so they are not covered.

## Next
- Add new dye families to `dye_rgb`'s suffix list.
