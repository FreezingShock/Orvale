# Aimed outline round the new flowers (21 Dec 2026)

## Made
- `terrane_props`: the aimed outline is now a screen-space silhouette line. The old one grew every face by a hair, which
  on intersecting flat cards (the flowers) drew lines across the plant. Now: the aimed model marks its pixels (depth at
  the near plane), eight colourless shifted copies widen the mark one line width (closes slivers), and eight white
  copies at twice the width show only off the mark. Only the aimed cell's instances are drawn (`Chunk::cells`).
- The draw moved to the end of the water pass, so figures and rain are not cut out by the mark.
- Capture view `flower_lab_aim`.

## Verified
- Software-Vulkan before/after: all 16 flowers with wind on, two potted flowers, a lantern. Tests for terrane_core,
  terrane_props and terrane_app pass.

## Not verified
- Real GPU look and line width at 1440p (width is height / 540 pixels, at least 1.5).

## Next
- PC check, seed 7, `TERRANE_FLOWER_LAB=1`: preset `flower_lab_aim`. `TERRANE_POT_LAB=1`: eye 1925.5 183.2 1800.4
  looking at 1925.5 182.4 1798.5.
