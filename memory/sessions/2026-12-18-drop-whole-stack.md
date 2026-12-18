# 2026-12-18 Ctrl+Q and click-outside whole-stack drops

## Made
- Ctrl+Q throws the whole selected stack (Hud::throw_slot_all); plain Q still throws one.
- A stack carried in the Pack (click-held or dragged) that is clicked or released on blank space outside the Pack is thrown whole, like Ctrl+Q (hud::update pushes to Hud::throw_out; App::throw_released throws it).
- throw_slot split into throw_slot, throw_slot_all, throw_stack.

## Verified (and how)
- `cargo check -p terrane_app` passes on Linux.

## Not verified
- Not run in the game. Blank-space test uses `is_pointer_over_egui` plus Pack panel rect, so block menus or the creative window may count as "outside" or swallow the click; needs a look on PC/Mac.
- No test or script added.

## Next
- Check on a real run; add a TERRANE_INPUT script if the blank-space rule misfires.
