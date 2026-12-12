# Coarse push capped at half a block

Status: Decided (12 Dec 2026). Amends 2026-12-12-lod-band-coarse-stays.md.

The coarse copy's depth push grew with distance (0.2% per level). At some distance it equalled a whole-block gap between a coarse top and a fine top, and the two z-fought in rows across the flat layer. It showed flying high, on whole y layers, until the finer chunks unloaded. The push is now capped at 0.5 blocks along the ray (`lod::COARSE_PUSH_MAX`, mirrored in `shader.wgsl`). Integer height gaps (1 or more) can no longer meet it, and a coplanar fine top still wins.
