# Model blocks (state blocks drawn as fine-voxel models)

First user: the lantern. Built to be reused (fences, chests, doors, lampposts).

**One id per state.** A model with states (standing, hanging, wall east/west/south/north) takes one block id per state. The first id of the group is the base: it is the item, it is what breaking drops, and it is the floor state. `terrane_core::model` holds the table (`register`, `info`, `base`, `state_id`, `Attach`, `Dir`).

**Rendering.** State ids are prop blocks: the mesher treats them as air, the body walks through them, and the app draws them as fine-voxel props (`PlantContent::placed`, grid 16). They do not occlude light. Lights are marked with `block::mark_lamp_block` (replaces `== LANTERN` checks).

**Placing.** `model::choose(id, normal, look, supported)` picks the state: the clicked face first, then floor, ceiling, and walls nearest the facing direction. Placement needs air; the player's own body never blocks it.

**Targeting.** `ray::cast` hits a model only where its box is (`model::ray_box`), so the aim passes through the empty part of the cell. The outline draws the box.

**Support.** `orvale_core::models::supports(block, attach)`: a solid cube (not water, leaves, glass or another model). `worker::drop_unsupported` runs after a break and cascades, across chunk borders too, and drops the base item.

**Saves.** Ids are saved by name (`ids::BLOCK_IDS`); new states are appended at the end of `blocks::DEFS`. The gen cache folder changes by itself (`gencache::SOURCES` includes `model.rs`).

**Worldgen.** `SpawnContent::state_block(dx, dy, dz, seed)` lets a structure place a state block. It applies at full detail only; coarse LOD cells skip it so it never hides paving. The village uses it for eave, wall and lamppost lanterns.

**Art.** Code-generated in `orvale_core/src/models.rs`: one drawn north-facing wall model, rotated in 90 degree steps. Sprites are named `model_<name>_*` (a block name would clash in the catalogue test).

**Testing.** `TERRANE_LANTERN_LAB=1` fixture, preset `lantern_lab`, script `lantern_place.input` (uses `stand`), worker unit tests, `tests/village_lanterns.rs`.

## Slabs and fences (carpentry, 7 Dec 2026)

Built on this system; game rules live in `orvale_core/src/carpentry.rs`.

- **Slabs** are `Shape::Slab{top}`: one id for the bottom half and one for the top half of each base block (plank, birch, dark oak, grass variants, dirt, sand, snow, path, gravel, clay, packed earth, peat, stone, cobble, mossy cobble, dark stone, sandstone). The double slab is the base full block: placing the other half merges into it. Any state breaks into the bottom slab (`model::base`). The mesher draws slabs (`slab_quads`, bits 58/59); `terrane_app/mesh.rs::expand` cuts them to the half with the base block's art, biome colour and season. They are `C_AIR` for light and coarse LOD maps them to the base block.
- **Collision** uses per-block collider boxes (`block::mark_collider`); the player walks onto a slab without jumping. The app's collision bits carry a part bitset and an id list so `Collision::block` returns the real id for collider cells.
- **Fences** are `Shape::Model`, non-solid, with a collider 1.5 tall (cannot be jumped). Rails are drawn at draw time from neighbours: cardinal fences and whole solid cubes, plus diagonal rails when no fence stands in either cell between. Aim box is the post only.
- **Village lampposts** are fences (post dy 1 to 4 plus arm); the lantern hangs from the arm.
- Known gaps: grass slab sides show soil (no turf fringe); fences and slabs do not hold wall lanterns; the slab crack overlay is skipped; fence states vanish at coarse LOD.
- Testing: `TERRANE_CARPENTRY_LAB=1`, preset `carpentry_lab`, script `carpentry_place.input`, `orvale_core` carpentry tests.
