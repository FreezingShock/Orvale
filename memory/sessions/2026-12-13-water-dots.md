# 2026-12-13 Fix blurry dots on water

## Made
- Removed the "wave crests on still water" block from `fs_surface` in `water.wgsl`. It multiplied two cosines of the world
  position, which makes a lattice of soft round pale blobs (about 3-4 blocks wide, about 8-10 apart) on open water. Seen
  from above a lake they read as blurry dots. WATER.md updated.

## Verified (how)
- Reproduced on lavapipe with preset `water_lake` (seed 7). Blobs stayed with TERRANE_WATER=low, TERRANE_LIGHTING=old, reflections,
  godrays, post, cloud cache, particles, fog banks, puddles and water-rain off, and with seabed/ground props removed, so not
  those. Debug output of the vertex attributes showed no blob either. Zeroing the crest term removed every blob.

## Not verified
- Not seen on a real GPU or in Nate's Marsh view; the cause is the same code on every biome and path.
- Cost: removing a few ALU ops from a pixel shader; not benched.

## Next
- If the water now reads flat from above, a pixel-snapped, hash-based sparkle can replace it (not soft).
