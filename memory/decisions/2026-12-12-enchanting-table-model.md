# Enchanting table is a model block with a live book

Status: accepted (12 Dec 2026)

The table stays one block id and becomes a fine-voxel model (stone, red cloth, corner diamonds). The floating book is drawn live
from a small rig and animation state, not baked into the block, because a block sprite cannot move. Tables are found through a
registry fed by the mesher's placed-prop scan, so there is no extra per-chunk data and no per-frame world scan. The book costs
nothing when no table is within 24 blocks, and `TERRANE_TABLE_BOOK=off` removes it.
