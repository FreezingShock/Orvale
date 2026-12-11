# Blend tint and crisp spill (11 Dec)
## Made
- shader.wgsl `fringe_over`: grass spill colour now multiplied by the baked light (`in.bake`) like the plain grass top, and recoloured by the season in place (hosts like dirt are not seasonal). Removed the 50% fade and the grain dither, so the band is the block's own texels. Integer (PCG) texel hash replaces the sin() hash, which streaked far from the origin. Ragged depth now varies along the edge (it varied by v-row only, giving stripes on V-axis sides).
## Verified (and how)
- Release build compiles; lavapipe captures `blend_side`, `blend_biome` run with no shader error (/mnt/project-files/blend-fix/).
## Not verified
- Real GPU look; bench before/after (hash got cheaper, one multiply added; not measured); winter and spring tint.
## Next
- PC GPU check of blend_side, blend_biome in all seasons.

## Added (same PR): wrong-height spill
- blend.rs `face_fringe`: on a top face a neighbour spills only if no ground block sits above it (its own top is at this height). Before, grass whose column was covered (placed block, wall) spilled onto lower tops. New test; open-sky helper in the old tests. Core tests pass (285). Not seen in a render: the exact scene from Nate's shots was not reproduced; PC check needed.
