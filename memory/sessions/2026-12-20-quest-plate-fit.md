# Quest rows survive a crowded plate (20 Dec 2026)

## Made
- Cause of the vanishing QUESTS section (PC, pin + taken errand on a 720p screen): `fit` dropped whole sections when the plate was too tall; two quest rows (66 pt each) pushed QUESTS over, so the section left with both rows and Kindling.
- `fit` now trims a section's last rows down to one before dropping it. Quest rows are built in `shown` order (rising first), so the row kept is the best one.
- Test runs the real path (slots then fit): pin + taken errand, roomy = two rows, short = one row, corn arrives = the errand stays.

## Verified
- orvale_game lib tests pass.

## Not verified
- Real-GPU look on the PC at 720p.

## Next
- PC rerun of pin + corn.
