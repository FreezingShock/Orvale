# 2026-12-13 Bows overhaul, part 2: skeleton draw stages

## Made
- Skeleton draw time comes from the oak bow's stages (to `skeleton_stage`, 0.75 s) plus a 0.25 s hold (was a flat 0.9 s);
  a glint at each stage passed.
- The baked string left the skeleton rig. `humanoid::skeleton_string(pull, nocked)` is drawn on the bow arm each frame
  (`Shown::bow`), so players see the string come back and the arrow nocked through the stages.
- `Crowd::model` to reach a figure's joints. Preset `mob_skeleton_draw` (slack, stage 1, stage 2, hold).

## Verified (and how)
- core, engine and app tests pass. Headless capture of `mob_skeleton_draw` checked zoomed: V string and nocked arrow
  visible, head forward, string on the archer's side. Shots in /mnt/project-files/bows-overhaul/.

## Not verified
- GPU or live fight. At play distance the string is thin; judged only on lavapipe.

## Next
- Third-person draw pose with the bow arm out; stuck arrows turn with the creature's facing.

## Part 3 (same day, Nate: "string and arrow should look like the player's")
- The skeleton rig no longer has a bow. The app draws the player's oak bow item, `item_forge::bow_string` and the nocked
  arrow in its left hand (`humanoid::SKELETON_FIST`, `hud::model::draw_held_fist`, no dwarf fist). `skeleton_string` removed.
- Verified: tests pass; `mob_skeleton_draw` captured and zoomed (/mnt/project-files/bows-overhaul/skeleton_player_bow_zoom.png).
- Not verified: GPU; the bow's tilt in the skeleton's hand follows the player's third-person grip and may want its own.

## Part 4
- Arrows stuck in a creature turn with its facing (`Arrow::ride`, `turn_with`); test added.
- Third-person draw: bow arm straighter (BOW_DRAW elbow -0.9 -> -1.6), so the bow is held out at the fist; the string
  sits near the chest because the dwarf arm is short (the bow's D shape is correct: tips and string toward the archer).
- Verified: tests; capture `combat_bow_k3_side`. Not verified: GPU.

## Part 5 (PC GPU check: pale staircase at full draw in first person)
- The string is now thin boxes along its true line (a third of a voxel), not whole grid voxels; the nocked arrow's
  voxels are 0.45 (fletching 0.6) of a voxel across the shaft. Preset `mob_bow_stuck_close` proves arrows stay in a body.
- Verified: tests; captures s100/s60 and the close stuck scene. Not verified: GPU.
