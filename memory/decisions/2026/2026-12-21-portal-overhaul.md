# Portals: solid voxel swirl, always animated, walked straight through

Status: Decided (Nathan, 21 Dec 2026). Replaces the look, the arrival spot and the return portal's opening rule of
`2026-12-14-thinway-conjure.md`; the wheel, the beats and the slots there still stand.

- A portal is opaque. The swirl is voxels on one fixed grid; it moves through colour, size and depth. Nothing fades near the eye.
- It moves at every stage: trace, frame blocks locking in, filling inward, idle, waking as you come near, crossing, closing.
- Walk in, come out: the arrival stands `gateway::EXIT` (0.75 blocks) out of the far portal, with the walk's speed, view
  angle and sideways place kept.
- The Garden's portal home stands open for good (it used to conjure within 8 blocks). Still gray, still turns to the
  player, now eased, and not within 3.5 blocks. The home world loads behind it within 20 blocks and is let go past 30.
- The next world's chunks go to a second pool on the GPU before the crossing; the crossing only swaps pools.
