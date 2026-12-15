# Bestiary tier arrows (15 Dec)
## Made
- Tier II+ reward lines show running totals `3 -> 4` (glyph E061 right arrow); Tier I and Hearth XP stay plain (+1, +5). New `SlotReward::StatStep`, `tier_rewards(e, t)`.
- Collections milestones are one-time grants, not stacking, so unchanged.
## Verified
- `cargo test -p orvale_core` bestiary + step_tests pass.
## Not verified
- orvale_game (book.rs StatStep drawing) not compiled here (no alsa); no capture. Needs CI and a GPU look: does E061 render inside the amount run, and is the amount column wide enough.
## Next
- Capture a Zombie IV tooltip once built.
