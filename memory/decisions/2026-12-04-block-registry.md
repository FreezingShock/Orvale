# Blocks are data: a registry in the engine, the block list in the game

**Decided** (4 Dec 2026, thread "Build a full block registry and items", at Nathan's request for a large block set).
The rest of the plan (shapes, items, particles and sounds, interaction) is **Planned** in the stages below.

**Why:** block behaviour (name, colour, hardness, break power, light, shape) lived in code spread over `Block` matches in
`breaking.rs`, `loot.rs`, `palette.rs` and the mesh colour lookup. A new block meant editing five files. Engine code must
not name the game, so the engine defines the shape of a definition and the game supplies the list.

**Decisions**

- `terrane_core/src/registry.rs` holds the types only: `BlockDef`, `Shape`, `Tool`, `Material`, and `Registry` with
  `get`, `id_of` and `validate`. It names no block and no game. An id is the entry's index in the table, one byte.
- `crates/orvale/src/blocks.rs` holds the table, `DEFS`. Ids 0 to 41 are the legacy blocks (same bytes as
  `terrane_core::block::Block`, same colours, same hardness). New blocks start at `FIRST_NEW_ID` (42). Never reorder
  or remove an entry: ids are stored in saves and the chunk cache.
- Break rules read hardness and break power from the table. Power is a tier: 0 bare hands, 1 wood, 2 stone, 3 iron.
  A block that needs more power than the player has is not broken. Creative still breaks at once.
- The app's mesh colour comes from `orvale::blocks::color` and is passed into `mesh::expand` by `mesher.rs`, which is
  already a known break. `mesh.rs` does not name the game, so the boundary guard holds without a new entry.
- Shapes (`Slab`, `Cross`) are declared but no block uses them yet. The mesher draws cubes only until the shapes pass.
- Light (`light`, 0 to 15) is data for the lighting pass. Lanterns still light through the occlusion grid.
- Instabreak (`instabreak`): one hit breaks the block in Survival, whatever its hardness. The held-button loop that
  keeps breaking blocks swept over reads this flag; the "Keep mining" thread owns the loop, save and outline. Plants
  and props are table entries with `Shape::Cross` and `solid: false` (ids 58 to 65 and the roses and wheat).
  Nothing places them yet, and the shapes stage draws them.

**Stages**

1. **Registry and starter cubes (this PR).** Table, validation, legacy parity, 16 new cube blocks (stone and brick,
   wood, earth, three ore tiers, one glowing stone), break rules from the table.
2. **Shapes.** Slabs, stairs, fences, walk-through plants: the mesher, collision and the tests of each shape.
3. **Items.** Every block is an item, placeable, with an inventory icon and an in-hand model. Waits for the hotbar (#118).
4. **Particles and sounds.** Break particles in the block colour; place, step and break sounds from `Material`.
   No audio crate is in the repo yet; any choice needs a licence check (CC0 or synthesised only).
5. **Interaction.** Doors, chests, crafting table; the block list gains an interaction field then.

**Applies to:** every thread that adds or changes a block. Add the block to `DEFS` only, and run
`cargo test --release -p orvale blocks`.
