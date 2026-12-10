# Leaves switch whole at the middle of the LOD band

Status: Decided (8 Dec 2026, render audit thread; builds on 2026-12-04-crossfade-radius-and-leaves).

## Decision
- Leaves still take no dither crossfade. They now switch from one ring to the next at the middle of the band, in `fs_leaf` (`leaf_ring_keep`): the finer ring's leaves show where the ground is more than half a coarse chunk inside its edge, the coarser ring's everywhere else.
- Before, both rings drew leaves across the whole band, so coarse leaf cells stood inside fine trees.
- At level 1 and up the hole share is halved, because those levels have no inner leaf layer behind a hole.

Not seen on a real GPU yet.
