# 2026-12-10 Leaf tufts after Bushy Leaves Enhanced

## Made
- push_fins now builds tufts, the method of Bushy Leaves Enhanced (Doomed_Artemis, MIT, read from
  github.com/DoomedArtemis/ResourcePacksManager resource_packs/bushy_leaves_enhanced, models broad/conifer/lush/airy/blossom 0-2):
  full cube + per face two tufts, each an 11/16 panel plus a 2/16 strip, 1.75/16 off the face, hinged 45 deg about
  one face axis (one tuft per axis), half dipping into the block. Ours: random spot, size 0.55-0.75, hinge 30-55 deg
  either way, strip side, per cell from the world hash. Credit in docs/REFERENCE.md.
- Universal Bushy Leaves is CC-BY-NC-SA: not read or copied. Optimized Bushy Leaves (ARR) only informed #837.

## Verified
- Release build. Headless captures v8_*.png (left: main after #839 fins, right: tufts) in /mnt/project-files/bushy-leaves/.
- Leaf-pass quads on the leaf presets (temporary counter, seed 7): cards (before #837) 4.74M, fins ~2.2M, tufts 3.46M.

## Not verified
- No GPU run, no frame-time bench.

## Next
- PC A/B through the queue (TERRANE_LEAF_FINS=0 vs default).
- Dense leaf faces now return to the usual holes between 8 and 24 blocks (was 66-110), after the PC read that fins looked like block-scale clumps at 30 blocks (v9_leaves.png).
