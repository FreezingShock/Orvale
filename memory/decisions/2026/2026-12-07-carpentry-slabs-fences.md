# Slabs and fences for every plank, ground slabs
Status: accepted (7 Dec 2026, Nate's request; GPU check pending)

- Three plank woods exist (oak, birch, dark oak); each gets a slab pair and a fence. No new woods added.
- Ground slabs for paths: grass (4 biome variants), dirt, sand, snow, path, gravel, clay, packed earth, peat, stone, cobble, mossy cobble, dark stone, sandstone.
- One id per state (bottom, top); double slab = the base full block, placing the other half merges.
- Fences connect to fences and whole solid cubes, diagonally when no fence sits in the cells between. Collider 1.5 tall.
- Village lampposts are fences now (post and arm); lanterns never hang on logs.
- Total block ids 128 of 256.
