# 2026-12-21 Character select buttons ease in and out

## Made
- characters.rs: the buttons fade with the screen's entrance and fade out (sliding down a little) when the camera
  travels or Play pushes in, instead of popping in late and vanishing. No clicks until they are nearly in or while leaving.
- Enter in the name field creates the character.

## Verified (and how)
- `cargo test -p orvale_game` (46 pass). Headless screenshots of the creation view show the buttons in place.

## Not verified
- The fades and Enter-to-create were not seen in motion or typed: scripted `menu type` does not reach the egui field here.
- No load benchmark: headless software timing is not trustworthy; needs a PC run.

## Next
- PC before/after of select entry time and the hall's first lit frame.
