# Grass as weighted model variants; Dry Grass and Red Shrub blocks (17 Dec 2026)

Status: Decided (Nate, 17 Dec 2026: overhaul grass models and spawning from his Blockbench blockstates, models and PNGs;
desert grass becomes a new item, Dry Grass, also on beaches). Built and captured headless; GPU check pending.

- One plant, several models: `grass_models::FAMILIES` is the blockstate, picked per cell by a seed hash. New plants add
  a family, not a sprite per biome.
- The art stays code-made voxels (fixed point: no image textures). Nate's PNGs set the method (grey blades, coloured tips,
  edge cards leaning out), not pixels; the pack's own art is not copied.
- Dry Grass and Red Shrub are blocks at the end of the table. Picked wild dry tufts are Dry Grass.
- Tinted plants keep three lightness steps; the variants multiply the library (29 MB), offset by a threaded build.
