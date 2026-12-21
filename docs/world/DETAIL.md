# Detail rulebook

How rich a place feels up close. Read before any pass on trees, plants, props, buildings or the look. Newest from Nate wins.

Check your work with `tools/snap.sh` (3D views of any spot, the Garden included, in seconds a view; see `docs/kb/PATTERNS.md`).

1. Far more intricate detail, everywhere: no flat, empty stretch of ground wider than a few blocks. (manual)
2. Trees everywhere they belong, custom-built, mixed sizes and canopy heights; 3 sizes per species. (test: `trees_grow_everywhere_they_should`)
3. Forest floor: fallen logs, stumps, mossy boulders, ferns, litter, moss. (manual)
4. Ground plants come in clumps, not salt-and-pepper; weighted model variants per cell. (manual; `grasscensus` measures cover)
5. Every land biome has its plants drawn. (test: `every_land_biome_has_its_plants_drawn`)
6. Cover targets: meadow about 22-28% planted; sparse biomes stay sparse (desert dry grass 80% / red shrub 20%). (tool: `grasscensus`)
7. Blocks for terrain, fine voxels (~1/10 block) for props and critters. (manual)
8. Block art is code-made from world position; no image textures. Flat palette colours, grid-snapped shadows, fog into sky colour, blue-purple shade never black. (manual; `docs/game/BLOCK_ART.md`)
9. The Orvale look: sunset palette, Marcellus and Spectral type, cairn mark. (manual)
10. Leaves and grass colours follow each biome; maple red and cherry pink all year, thinner in winter with snow. (manual)
11. Crop stages each have their own hitbox, lower when younger; crops regrow at the smallest stage. (manual)
12. Every build adds life: scarecrows, lanterns, fences, barrels, signs, hedges near buildings. (manual)
13. A new detail must not cost load time: bench before and after, toggle if heavy. (manual)
14. Old oaks have great trunks and drooping custom canopies; trees everywhere, never a bare stretch. (manual)
15. More buildings, scarecrows and terrain variation; fields vary in size and look. (manual)
16. A huge crown needs a wide tree scan: `old_oak::REACH` is 28, so `tree_cell` reads 5x5 grid cells, and where two trees overlap wood wins over leaves. Old oaks stay 26 blocks off the arrival line. (test: `all_variants_have_wood_and_leaves_in_reach`, `portal_and_spawn_stay_clear`)
17. Ground is never one material (Nate, 21 Dec; test: `garden_layout::tests`, manual `tools/snap.sh`): all Garden ground comes from `garden_layout/palette.rs`. The plaza is bands of gravel brick, stone brick, mossy stone and cobble with grass patches and four planters; the avenue mixes stone brick, mossy brick, cobble and gravel brick and has a gravel/coarse-dirt shoulder; paths mix path, coarse dirt and gravel in drifts; verges and the wild coast carry flowers in colour drifts, ferns, bracken and mushrooms; farm edges use low cobble and stone walls, never full cobble cubes. Tillable soil stays dirt or coarse dirt. A new ground block goes in `palette.rs`, and `is_path_surface` lists the walkable ones.

## Ideas to try
- Wear and weathering on paths and walls; moss on north faces; puddle and petal drift near water and cherry groves; a detail-density map per zone to find bare spots; per-building prop lists (barn: hay, cart, tools).

## How to add a rule
Append new rules from Nate with his date, marked test or manual. Work that teaches a lesson adds a rule in the same PR.
