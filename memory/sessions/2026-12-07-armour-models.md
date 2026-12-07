# 2026-12-07: armour models on the dwarf

## Made
- `orvale_core::armour_model`: voxel armour (helmet, chestplate, leggings, boots) for the 8 sets (wood, slate, forgeplate, sunbrass, azure, glow steel, rime, verdant), merged into the dwarf's own rig so it follows the animated limbs. No armour models existed before.
- Fit: each piece is a one-voxel shell outside the body and replaces the body voxels it covers (no doubled cells, so no z-fighting; a unit test checks it). A helmet replaces the hat, hood and hair crown. Pauldrons are part of the arms.
- Worn gear in `profile.equipment.armour` now shows on the player in the world and in the Pack preview (`Character::ensure_worn` / `model_worn`, cached per kind and worn set).
- Capture presets `dwarf_armour_<set>_<front|side|back>` and `dwarf_armour_pieces_<front|side>`.

## Verified (and how)
- `cargo test -p orvale_core` armour_model tests; release build of orvale_game.
- Headless lavapipe captures of every set from front, side and back: no visible clipping. Screenshots in /mnt/project-files/armor-models/.

## Not verified
- GPU check on the PC (pending). Walking-pose clipping at extreme swing was only seen in the sprint pose.
- Sunbrass/rime accent trims look bright in sun; may want a tone-down after a look.

## Next
- Per-piece art polish per set, gloves/cloak on the model, third-person armour check in play.
