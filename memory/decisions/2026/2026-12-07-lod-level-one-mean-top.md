# Level-1 column tops use the mean of their four fine heights

Status: Decided 7 Dec 2026 (Nate: "Both, then check on PC" on the striped-ground card; this is the height-match half).

Why: the top walls are fixed (2026-12-06-lod-top-walls.md). Remaining one-block steps at ring edges came from the
level-1 top being the centre sample. Rounding alone moved it off the fine tops next to it. The mean of the four fine
heights matches them more often.

Measured (`tests/lod_match.rs`, total absolute mismatch over a 4x4 block of level-1 chunks):
- seed 7: 5514 to 4614; seed 2026: 19828 to 15324; seed 1: 6013 to 4919 (about 20% less).
- This is a small gain. It does not remove the steps; the seam walls still shade as ground (mode 6).

Cost: level-1 columns make 3 more height calls per column. On the 4-core box `bench 7` read level 1 at 1.67 to
2.16 ms per chunk; the box is noisy (about 10% between runs), so the PC needs a `bench` run before this is trusted.

Not changed: levels 2 and up keep their 3x3 centre sampling.
