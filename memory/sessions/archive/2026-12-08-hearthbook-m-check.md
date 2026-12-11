# Hearthbook M-key check (8 Dec 2026)

## Made
- Scripted input: `expect book open|closed` checks the Hearthbook itself (hud.book_open), not only the Pack. The log line now shows `book open|closed`.
- `hearthbook_main_clicks.input` asserts the Pack and the book are open after M, so a run cannot pass with the page closed.

## Verified (and how)
- Headless (xvfb, TERRANE_INPUT), at each commit from 0bda7e5 (before #592) through bc73bad (#596, current head): `expect pack open` and the M press pass every time, and the Hearthbook shows on the shot.
- Full `hearthbook_main_clicks.input` on the head: exit 0, every main slot and Options opens.

## Not verified
- The PC GPU check failure ("M shows the world only, menu closed after M"). It did not reproduce headless on any commit tested. The cause is not found.

## Next
- Re-run the PC check with the new `expect book open` line. If it fails there, the cause is in the GPU or window path, not the commits tested here.
