# 2026-12-10 Bushy leaf fins (opt-in)

## Made
- `TERRANE_CARD_STYLE=bushy`: leaf blocks keep their holed faces near the camera and each exposed face grows fins,
  copied from Optimized Bushy Leaves' `base_bushy_leaves1..4` models (full cube + 8 double-sided "bush" planes, each
  culled with its face): one vertical spoke per side face (0.5 to 1.0 block from centre, 12.5-22.5 deg off normal),
  two crossed planes ~100 deg apart above top faces and below bottom faces (0.5 block, rescaled 1/cos 22.5).
- Shader kind 7 is now the fin: holes rise toward the tip (FIN_TIP 0.4), dropped past 110 blocks. Classic cards use kind 6 like soft.
- Default stays soft cards. Source: github.com/B1uberri/Optimized-Bushy-Leaves (geometry only; art stays procedural).

## Verified
- Release build, terrane_core tests pass. Headless lavapipe captures (leaves, leaves_close, leaves_mid, leaves_edge),
  soft vs bushy side by side in /mnt/project-files/bushy-leaves/.
- Quad cost by construction: soft is 6 quads per exposed leaf cell face; bushy is 1 face + 1 (side) or 2 (top/bottom) fins.

## Not verified
- Not seen on a real GPU. No timed bench. Close up, bushy reads more cubic than soft because the block face stays drawn.

## Next
- PC A/B of soft vs bushy (frame time, look). If Nate prefers bushy, flip the default; consider fewer holes on the cube
  face (the packs often make it near-opaque) and wider fins.
