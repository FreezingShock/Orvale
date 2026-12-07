# A log, plank, slab and fence for every tree species
Status: accepted (7 Dec 2026, Nate: planks for every wood type; GPU check pending)

- The world had two log blocks (`trunk` for every species, `birch`). Spruce, maple, acacia, willow and palm now grow from their own logs; oak, bush, sapling and elder tree keep `trunk`; the village keeps its dark planks (no dark log).
- Mechanism: `tree::set_wood_id` registry in the engine, filled by the game before generation; level-0 chunks only.
- New ids are appended after the first carpentry set so its ids do not move.
- Grass slab sides: mode 7 and a shifted fringe in the shader. Fence aim has arms; slab breaks show cracks.
