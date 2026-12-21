# First-person held outline tidy (17 Dec 2026)

## Made
- Nate saw stray inner contour lines and odd slivers on a detailed held model (verdant sword) in first person; third person was fine.
- Cause: the inverted-hull rim of every raised voxel layer pokes past that layer's edge and shows over the lower layer when the model is held close.
- Fix: `Frame::hull_faces_far` pushes the first-person rim `HELD_RIM_FAR` (0.3 blocks) straight away from the eye. Same pixels, but behind the model's own surfaces, so only the silhouette rim shows. Third person and drops are unchanged.

## Verified
- Release build; headless captures of verdant, glow steel and iron swords (outline only and both): /mnt/project-files/held-enchant-glint/detailed_after_fix.png.

## Not verified
- Real GPU; the extreme close/swing angles beyond s45 and s100; third person re-check.

## Next
- If an item is thicker than 0.3 blocks in hand, raise `HELD_RIM_FAR`.
