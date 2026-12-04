# Removed plants are a marker in the chunk's edit delta

Status: Decided (4 Dec 2026, plant breaking PR).

Generated plants (grass, flowers, bushes, pebbles) are props, not blocks, so breaking one cannot set a block to air.
Each removed plant is saved as an entry in the chunk's edit delta (`terrane_core::edit::Overrides`): the voxel
index, then the marker byte `PLANT_GONE` (255) instead of a block id. Old saves have no such entries and still load.

A removal is kept apart from the block at its voxel. A block placed on a removed plant's cell, then broken, leaves
the plant gone.

The plant a sprite breaks as is its registry entry (`orvale::ground::plant_block`). Sprites map to the eight plant
entries plus wheat; the mapping is a choice made here and should be revisited when plants get their own items.

Revisit when: plants become blocks in the block grid (then the marker goes), or when a removed plant must come back
(e.g. a regrow mechanic).
