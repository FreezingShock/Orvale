# 2026-12-13 Maple Spruce and Cherry Blossom biomes (new biomes PR 2)

## Made
- Biome::MapleSpruce (replaces Autumn Woods, plus a belt above the forest) and Biome::Cherry in terrain.rs, with
  grass colours, tree density, trail fade, forest floor, spawn list (Autumn -> MapleSpruce), gencache BIOMES.
- Trees: tall maple, tall spruce, giant spruce (2x2), cherry; mix 60/30/10. `tree::set_leaf_id` maps AutumnLeaf and
  GoldLeaf to maple_leaf and cherry_leaf; cherry wood and giant spruce get their logs. MAX_HEIGHT 18 -> 32.
- Ground rules: petal drifts (break as cherry_petals 1-2) in Cherry; fern, bracken, litter in Maple Spruce. Names,
  sky and ambient arms. Cherry bark lightened (read near-black in shade).
- `biomemap` tool.

## Verified (and how)
- cargo test --release -p terrane_core and -p orvale_core pass.
- biomemap shares (seeds 7/2026/1): Maple Spruce 7.4/9.3/10.3%, Cherry 3.1/2.7/3.2%.
- bench seed 7, 3 runs each: generate 5.2 s base vs 5.3-5.4 s (about +3-5%, inside run noise of +-10%); fancy leaf
  quads in view 2.41M -> 2.76M (+14%: taller, denser trees near spawn).
- Headless captures (seed 7): /mnt/project-files/new-biomes/pr2-biomes/.

## Not verified
- No GPU frame time on PC or Mac for the extra leaf quads. World digests change (intended).
- Cherry grass still follows seasons (olive in autumn); maple/cherry leaves have no winter thinning yet.

## Next
- PR 3 forest floor, PR 4 petals particles + season mode for the new leaves and cherry grass.

## Player notes
- New biomes: Maple Spruce Forest (red maples among tall and giant spruce, replacing Autumn Woods) and Cherry Blossom
  Forest (pink cherry trees, pale grass, fallen petals).
