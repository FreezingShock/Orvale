# 2026-12-10 Blobby tree crowns

## Made
- tree.rs `clump` (every leafy clump of the broadleaf species) is a blob: main ellipsoid plus two smaller lobes
  pushed 0.35 r off-centre, rim cells drop out 15-50% (more toward the rim, so corners go missing), and 12% of
  cells just past the rim stay as stray tufts. Clamped to MAX_REACH and MAX_HEIGHT. Spruce rings and palm fronds untouched.

## Verified
- terrane_core tests pass. Digest changes (world changed on purpose), same on repeat:
  seed 7 9a7ce01e2d7d1b9d -> 99b20150ef867e44; seed 2026 254ccbe3eb87a2dc -> 6d1d018428f6b1a1;
  seed 1 ad01eb667eee6226 -> e111d00e38d03a66.
- Headless captures tree_*.png in /mnt/project-files/bushy-leaves/ (left main, right this).

## Not verified
- No GPU run. Load-order independence relies on per-tree rolls (unchanged mechanism), not re-tested by a load-order test.

## Next
- GPU look check with #842's tufts.
