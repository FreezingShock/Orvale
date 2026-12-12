# Pack tab buttons, round three (12 Dec 2026)

## Made
- Crafting button's anvil is now the anvil glyph E047 (grey); old 12 pixel anvil sprite removed.
- All tab glyphs are centred in x, sit 2 points above centre, key letters 10 pt clear of the art; crafting button aligned with the face buttons (y +5); selection bar sits right under the button (+3).

## Verified (and how)
- `cargo test -p terrane_app pack`, `-p orvale_core glyphs`; lavapipe capture glyphs_v2.input.

## Not verified
- Real GPU, Windows/Mac CI.

## Next
- Nate: anvil horn is faint at 7x7; say if you want a stronger one.
