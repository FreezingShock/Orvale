# 2026-12-08 hand grip: item only, no arm (Minecraft style)

Status: shipped in PR #646.

## Made
- First person: while an item is held the arm is not drawn (as in Minecraft); the bare arm shows only for an empty hand. Tools sit low and to the right, 1.2 times larger, handle running off the bottom of the screen (`TOOL_OFFSET`, `TOOL_SCALE` in `hud/model.rs`).
- Swing: tools chop forward (about 55 degrees, `swing_turn`), the sword slashes right to left in the screen plane; the item lifts and moves forward (`TOOL_LIFT`) so the head stays on screen.
- Pickaxe head turned a quarter about the handle so a tip drives into the ground (Nate, 8 Dec). Axe unchanged (Nate: "looks good"). Sword C raised along the forearm, flat side up.
- Third person keeps the modelled fist (closed palm, four fingers, thumb) on every tool handle.
- `grip_point` holds the bare shaft, not a pommel or a shovel D-grip.
- Capture presets accept `_sNN` (swing pinned at NN per cent): `hand_hold_iron_axe_s40`.

## Verified
- `cargo test -p terrane_app` passes (249). Captures on the Linux container (software GPU) for pickaxe, axe, hoe, shovel, sword, cobble, sunbrass ingot at s100/20/40/70, in /mnt/project-files/hand-grip-v2/.

## Not verified
- Nothing seen on a real GPU. Blocks and materials only moved, not redesigned.

## Next
- Look at the GPU check after merge. Idle sword rest is mostly the blade edge; revisit if Nate dislikes it.
