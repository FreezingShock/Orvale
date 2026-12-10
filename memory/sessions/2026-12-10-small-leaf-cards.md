# Smaller leaf cards (10 Dec 2026)

## Made
- Cards 0.6 -> 0.32 block, 0.18 off the face, spread 0.9 of the cell, 8 soft cards per cell (was 6). Idea from the
  leaf-overhaul handoff patch, applied by hand to the #886 baseline.

## Verified (sheet)
- leaves_close vs #886: smaller squares at the camera, more sky through the crown top. leaves_30/80: no visible change.
  Sheets: /mnt/project-files/bushy-leaves/sheet/*_small.png.

## Not verified
- GPU cost (+2 cards per cell, about +33% card quads). Lower close-up still shows some flat squares.
