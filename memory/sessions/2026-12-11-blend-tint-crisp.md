# Blend tint and crisp spill (11 Dec)
## Made
- shader.wgsl `fringe_over`: grass spill colour now multiplied by the baked light (`in.bake`) like the plain grass top, and recoloured by the season in place (hosts like dirt are not seasonal). Removed the 50% fade and the grain dither, so the band is the block's own texels. Integer (PCG) texel hash replaces the sin() hash, which streaked far from the origin. Ragged depth now varies along the edge (it varied by v-row only, giving stripes on V-axis sides).
## Verified (and how)
- Release build compiles; lavapipe captures `blend_side`, `blend_biome` run with no shader error (/mnt/project-files/blend-fix/).
## Not verified
- Real GPU look; bench before/after (hash got cheaper, one multiply added; not measured); winter and spring tint.
## Next
- PC GPU check of blend_side, blend_biome in all seasons.
