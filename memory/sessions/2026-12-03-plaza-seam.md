# Ground seam at the plaza: a real shadow, not a shader fault

## Made
- No code change. The seam on `stand_plaza` (and the `dwarf_*` poses at the same spot) is the sun's shadow of
  the village house east of the plaza, not a bug in `shader.wgsl`.
- The house's west eave is at x 13, 6 blocks above the plaza ground (world y 60, ground 54). The sun is about
  22 degrees up, so the eave's shadow lands on the ground at x = 13 - 6 x (0.807 / 0.371) = about -0.05. The spawn
  camera stands on x = 0 and looks down -z, so that line sits on the centre of the screen.

## Verified
- Under Xvfb with Mesa lavapipe (software Vulkan, not the PC's GPU), `preset:stand_plaza` on seed 7 shows the
  seam at x = 640 of 1280 on both 594db31 and e9d84b6 (latest main). Left of the line rgb(120,106,125), right
  rgb(76,76,109) at y = 600.
- Disabling the shadow lookup (`shadow()` returns 1.0) removes the seam. So the shader's shadow path is where
  the difference is produced.
- Moving the camera 6 blocks east or west moves the seam off screen, so the edge is fixed in the world on x = 0,
  not on the screen.
- Shadow casters limited to the plaza chunk (origin 0, 32, 0) keep the seam. Casters from other chunks alone
  do not produce it.
- Removing the house's quads (chunk 0, 32, 0; local x >= 12 and z >= 8) from the mesh removes the seam and the
  dark right half of the plaza. The shadow map is correct for the geometry it is given.
- Depth check: right of the line, the stored shadow-map depth is about 15 to 20 blocks nearer the sun than the
  ground, which is the eave above the ground. Left of the line it is not.

## Not verified
- Not seen on the PC's RTX 3060 Ti. The lavapipe render matches the PC's capture position, so the cause is
  geometry, not driver.
- Whether Nathan wants this look. The shadows are grid-snapped and hard by design (CLAUDE.md, fixed points),
  so a soft edge would change the look rather than fix a fault.

## Next
- Nathan decides: keep the shadow (it is correct), move the house so its eave shadow misses the spawn centre
  (a `village`/`gen` change for the village thread), or change the stand_plaza pose. See PITFALLS for the one-line
  warning.
