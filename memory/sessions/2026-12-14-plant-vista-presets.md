# Plant vista presets (14 Dec 2026)

## Made
- Capture presets `tall_meadow_vista` and `tall_pine_vista` (seed 7): the double-tall plants and ferns seen from 14 to 20 blocks up and back, so the middle distance (where the half-detail step works) is in frame. Pictures: /mnt/project-files/tall-plants/tall_*_vista.png.

## Why
PC A/B of #1363 on the close presets showed no measurable saving (inside noise). The heavy-LOD step is per chunk, and the camera's own chunk keeps full detail, so close presets cannot show it.

## Next
- Diagnose vertex vs fragment cost before changing the LOD: props GPU pass on `tall_meadow_vista` at 1920x1080 and at 960x540 (time that scales with pixels is overdraw), and with `TERRANE_HEAVY_LOD=0` (every heavy prop at half detail; a big drop means vertices) against default and against `TERRANE_TALL_PLANTS=off`.
