# One model per item: icons, drops, held items and placed plants (2026-12-04)

Status: Decided (Nathan's ask, 4 Dec 2026: grass must show as grass, drops replace the coloured cubes with a rarity
outline and their own glow, the same model is held in the hand, and items are placed correctly).

- Every item has one box model, `orvale::item_look::of(stack)`: a cube block is its block (grass cap and dirt sides on
  grassy ground, log rings, lamp cores, ore specks); a plant block is its world sprite; ingredients and gear have
  their own shapes. Icons, drops and held items all draw that model, so they cannot disagree.
- Icons are baked on the CPU (`terrane_app::icon_bake`) once per item at 64 px and cached as egui textures. Blocks are
  seen at the three-quarter angle, plants nearly side on, tools along the diagonal. No textures: flat face shading,
  shade leaning blue-purple, a NIGHT outline.
- Drops: the model at about a third of a block, a rim in the rarity colour (back faces of a grown shell, with a clear
  depth-only copy of the model in front so the rim shows only past the outer edge), a faint halo and a ground pool in
  the item's own colour. The old sparkle ring is gone.
- Held: the selected hotbar stack hangs from the right fist, in first person (in the hand's pass) and on the
  third-person figure, with a grip per form (block, plant, tool, small).
- Placing: plant blocks (cross-shaped registry entries) are drawn as their sprite, not as a cube. The engine learns
  which blocks those are through `terrane_core::block::mark_prop_block` (generic; nothing is marked by default). Marked
  blocks mesh as air, are walk-through, and the mesher asks `PlantContent::placed` for the sprite. An oak log places
  as a trunk. Sap, gem dust and the sapling have no block form yet, and gear is not placed.
