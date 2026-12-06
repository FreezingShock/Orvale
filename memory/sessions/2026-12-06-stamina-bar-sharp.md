# Session: stamina bar in the sharp style, new sprint icon (6 Dec 2026)

## Made
- The stamina bar is a sharp, beveled plate (the hotbar's corner cut) with a bevel-ring frame and trough.
- A chip at the bar's left end holds a code-drawn running dwarf, replacing the cairn.
- Quarter dividers are short inset gaps in the trough, not full-height lines.
- Fill has a lit top band, ember body and shaded foot. Exhausted turns fill and icon rose and pulses.
- Capture presets hud_stamina_full, hud_stamina_half, hud_stamina_empty pin the bar value.
- Frame::poly (actor.rs): convex polygon in screen pixels, fanned. Bevel and limbs use it.

## Verified (and how)
- cargo test --release -p terrane_app --no-default-features: 177 passed. cargo check -p orvale_game passes.
- Headless Xvfb captures, seed 7, in /mnt/project-files/stamina/ (full, half, empty, strip zoom).

## Not verified
- Not seen on a real GPU. The PC run is still needed.
- Empty is shown as exhausted (rose, recover marker). The drain motion is unchanged and not checked in motion.

## Next
- PC GPU check while sprinting: drain trail and exhausted pulse.
