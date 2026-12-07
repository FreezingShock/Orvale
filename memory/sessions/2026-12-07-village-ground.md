# 2026-12-07 village ground: wheat out, grass in

## Made
- Desert ground block Wheat -> Grass with a straw colour (`DRY_GRASS`, `grass_color`); desert added to the grass colour blend.
- Steppe Wheat patches -> OliveLight.
- Village: furrows bare, flower beds and planter roses only. Wheat is a player crop later (Nathan).
- foliage::tint, treesheet and worldmap use `grass_color` so leaves and grass still match per biome.
- Decision: memory/decisions/2026/2026-12-07-no-wheat-ground.md.

## Verified (and how)
- cargo test terrane_core and orvale_core pass; release build of terrane_app builds.
- Headless captures (software renderer), seeds 2 (desert) and 1 (steppe), presets spawn_top and stand_plaza at summer noon,
  before (main 647f784) and after: desert and steppe villages now sit on patterned grass; furrows are tilled soil.

## Not verified
- Real GPU look (PC GPU check after merge).
- Roses are still flat untextured cubes (no art entry yet).

## Next
- Rose and other flat decor blocks need art or a cross-plant model.
- Tilled soil + planting is the farming feature (not started).
