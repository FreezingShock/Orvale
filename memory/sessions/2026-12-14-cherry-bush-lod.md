# Cherry bushes drop to half detail past 12 blocks

## Made
- `sprites::world_heavy` marks `model_cherry_bush_0..3` heavy, so they use the existing half-detail step (`TERRANE_HEAVY_LOD`, 12 blocks) like ferns.
- Full-detail vertices per stage 1542 / 4356 / 4872 / 5736; half detail 504 / 1536 / 1746 / 1824 (about a third).

## Verified
- orvale_core tests pass. Counts from `fine::mesh_greedy` on the stage voxels.

## Not verified
- PC GPU A/B of the props pass after the change. Close-up look is untouched by construction (full mesh within 12 blocks).

## Next
- PC A/B vs TERRANE_CHERRY_BUSHES=0 to confirm the props cost drops.
