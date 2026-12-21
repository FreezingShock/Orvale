# Bestiary tier arrows (15 Dec)
## Made
- Tier II+ reward lines show running totals `3 -> 4` (glyph E061 right arrow); Tier I and Hearth XP stay plain (+1, +5). New `SlotReward::StatStep`, `tier_rewards(e, t)`.
- Collections milestones are one-time grants, not stacking, so unchanged.
## Verified
- `cargo test -p orvale_core` bestiary + step_tests pass.
## Not verified
- orvale_game builds on Linux; headless capture shows the arrow in stat rows and the XP line.
## Next
- Capture: bestiary_arrows.input (Zombie Tier II tooltip, lavapipe), in /mnt/project-files/bestiary-arrows/. Arrow is glyph E061 drawn as a sprite (the text font has no glyph).
- GPU look still wanted.
