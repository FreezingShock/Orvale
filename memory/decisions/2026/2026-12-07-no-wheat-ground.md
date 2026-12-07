# No wheat as ground

Status: accepted (Nathan, 7 Dec 2026)

Wheat is a crop the player plants on tilled ground (a later feature). It is never a ground block.

- Desert ground is the Grass block, coloured `terrain::DRY_GRASS` (straw) through `terrain::grass_color(biome)`.
  Leaves in the desert share that colour (`foliage::tint`).
- Steppe patches use OliveLight instead of Wheat.
- The village places no wheat: furrows are bare tilled soil, flower beds and the planter hold roses only.
- `COLORS[Wheat]` is still used as a colour (meadow drift tint); that is not the block.

Update (7 Dec, later): rose and wheat are cross-shaped plant blocks drawn as sprites, never cubes. No block is
left as a plain cube (see docs/game/BLOCK_ART.md).
