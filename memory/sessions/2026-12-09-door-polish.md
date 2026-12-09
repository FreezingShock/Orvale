# Door polish (9 Dec 2026)

## Made
- A door can be placed in the cell the player stands in (the refusal in worker `place_block` is gone; soft colliders let the body walk out).
- Swing animation: `terrane_core::swing` (Swing, `ease` with windup and settle, 0.42 s), `orvale_core::doors::swing` (the door's voxels turning about the hinge post), `door_edits::toggle` holds the cells' props back (`block::hold_prop`) and the worker releases them just before the turn ends. `app/swings.rs` draws it; a second click mid-turn reverses from the current angle.
- Unit test: all 8 shapes turn the old slab exactly onto the new one.

## Verified
- cargo test terrane_core and orvale_core door tests pass. door_anim.input: place-where-standing PASS (count 4 to 3), walked out PASS. Headless frames show the door shut, then open, with no leftover ghost.

## Not verified
- Mid-turn look: headless shots wait for frames, so none landed inside the 0.42 s turn. Needs a GPU run watching it live.
- No frame-time bench of the swing (about 1k boxes with hidden faces culled, only while a door turns).

## Next
- GPU check of the animation feel; Nathan's call on thin oak and maple windows.

## Round 2 (Nate's lighting, hold and double-door report)
- Swing boxes use a new actor kind (PROP) that lights like the prop layer (face normal from derivatives, shadow and lamps read at the cell centre), instead of figure lighting.
- A held right button swings once (`door_held`, cleared on any release). The code had no auto-repeat I could find, so this guards a repeat I could not reproduce.
- `door_edits::seam_hit`: the closing plane of an open double door is aimable and swings both leaves. door_double.input (lab) passes 4 of 4.
- Not verified: the lighting match on a real GPU. In the lab run an open leaf shows lighter in one frame than in an earlier frame of the same state; cause unknown.
