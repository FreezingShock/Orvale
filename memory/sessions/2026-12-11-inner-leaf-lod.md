# Inner leaf planes only near the eye (11 Dec 2026)

## Made
- Inner leaf faces (kind 2, from #974) dither out from 22 to 28 blocks in fs_leaf and collapse in vs_main past
  INNER_FAR + 1 (was: drawn to 50 blocks). Wins back #974's cost (+0.2 to 0.5 ms p50 on the PC).

## Verified
- Headless at Fancy (XDG_CONFIG_HOME with leaf_quality = 3; captures default to quality 2!): vs main 0.19% /
  1.12% / 0.67% pixels on leaves_close/30/80, identical to the eye. Sheets bushy-leaves/sheet/*_innerlod.png.

## Not verified
- PC bench.
