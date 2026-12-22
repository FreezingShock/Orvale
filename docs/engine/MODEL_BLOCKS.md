# Model blocks (state blocks drawn as fine-voxel models)

First user: the lantern. Built to be reused (fences, chests, doors, lampposts).

**One id per state.** A model with states (standing, hanging, wall east/west/south/north) takes one block id per state. The first id of the group is the base: it is the item, it is what breaking drops, and it is the floor state. `terrane_core::model` holds the table (`register`, `info`, `base`, `state_id`, `Attach`, `Dir`).

**Rendering.** State ids are prop blocks: the mesher treats them as air, the body walks through them, and the app draws them as fine-voxel props (`PlantContent::placed`, grid 16). They do not occlude light. Lights are marked with `block::mark_lamp_block` (replaces `== LANTERN` checks).

**Placing.** `model::choose(id, normal, look, supported)` picks the state: the clicked face first, then floor, ceiling, and walls nearest the facing direction. Placement needs air; the player's own body never blocks it.

**Targeting.** `ray::cast` hits a model only where its box is (`model::ray_box`), so the aim passes through the empty part of the cell. The outline of a `mark_box_outline` model draws the box; every other prop-drawn block (plants, pots, lanterns) gets one line round its silhouette on screen (`PropLayer::draw_target`: the model marks its pixels at the near plane, widened one line width, then eight shifted white copies show only off the mark). It works for solid and flat-card meshes alike; do not grow faces along their normals for it.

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

### Species woods, turf fringe, aim arms, cracks (follow-up)

- **Every tree species has its own log** (`blocks::WOODS`): spruce, maple, acacia, willow and palm logs, each with a plank, a slab pair and a fence, a log-to-plank recipe (1 log gives 4 planks), slab (3 planks give 6) and fence (4 planks and 2 sticks give 3). Oak keeps `trunk`, birch keeps `birch`, bush and sapling keep `trunk`, and dark oak is the village's `dark_plank` (no log). The engine hook is generic: `tree::set_wood_id(species, id)` and `block::mark_tree_wood(id)` (map), called by `carpentry::register_woods` from `ground::mark_prop_blocks`. Only level-0 chunks place the species log; coarse LOD keeps the plain wood block (hidden under the canopy). The species mapping is in the gencache key (`carpentry::woods_source`).
- **Id layout**: the first set's slabs and fences keep their ids; the species logs, planks, then their slabs and fences are appended after (`blocks::build`).
- **Turf fringe**: the side face of a bottom slab carries mode 7 in the vertex alpha (`mesh.rs SLAB_SIDE_MODE`); the shader (`shader.wgsl`, `surface`) reads the upper half of the block's turf side, so the fringe hangs from the slab's top edge. Top slabs already line up.
- **Fence aim**: `StateDef::joins` makes `ray::cast` also hit an arm box toward each side that holds a fence or a whole solid block, so a rail can be pointed at. Diagonal rails are not aimable.
- **Slab cracks**: the break overlay covers the slab's half of the cell (`render/mod.rs set_cracks`, `frame.rs crack_span`).

### Performance of block states (7 Dec 2026)

Bench: `cargo run --release -p orvale_core --bin carpentrybench` (add `TERRANE_STATE_TABLES=off` for the old path); fixture `TERRANE_CARPENTRY_LAB=stress`; `woodfind` locates forests by log.

- Fence cells read tables built once (`carpentry::tables`): fence index, joinable cube, and each fence piece's sprite id. A fence cell (post and rails with diagonals): 207 ns before, 88 ns after.
- A chunk whose palette holds no marked block skips the placed-prop scan: 16 to 57 us per chunk (one 32^3 read) became a palette check of about a nanosecond.
- `edit::touched` adds the chunk across an x-z corner column, and the mesher reads that chunk's cell for diagonal rails, so a fence diagonal now connects across chunk corners and updates when either side changes. Only chunks already in memory are read; nothing is generated for it.
- Remeshing stays at chunk level (an edit remeshes its chunk and the chunks across the faces and the corner column it touches). A per-block patch of a chunk mesh is not done: the mesh is built whole from the padded grid, and a patch would need a change to the mesh layout.
- Collision for partial blocks: a collider box per block id in an atomic table read (`block::mark_collider`); slabs and fences add no per-cell work beyond that.
- Save size: an edit is 3 bytes (cell index and name slot) plus one name in the chunk's name list, so a fence or slab costs the same as any block; there is no per-state data.

## Doors (8 Dec 2026)

Rules in `terrane_core/src/door.rs` (no ids), game table and art in `orvale_core/src/doors.rs`, world edits in `orvale_core/src/door_edits.rs`.

- **Eight shapes per wood, one id each** (`blocks::DOORS`, 64 blocks). A door is a 4/16 thick slab on one cell edge; its state is the edge and the end that holds the handle. Open and closed are the same eight shapes (a door swings about its hinge corner, and the only other place it fits in the cell is the swapped shape), so `Door::toggled` is a swap that undoes itself. There is no timer and no animation state, so any number of fast clicks lands on a real shape.
- **Two cells tall.** Both cells hold the same block; a cell is the top half (window) when the cell below is a door of the same wood. Placing needs both cells free and a solid block under the bottom. Breaking either half takes both and drops one door (`model::StateDef::base_override` names the wood's shape 0). A door falls when the block under it goes.
- **Double doors** pair by shape (`Door::partners`): a swing turns the neighbour whose shape mirrors this one, in the same phase. Placing next to a door whose handle points here mirrors it.
- **Swing**: right click on a door (any held item) is `UseKind::Door`. The outline wraps both halves (`Aimed::other`).
- **Collision**: each shape has a collider (`mark_collider`) marked soft (`block::mark_soft_collider`): a body already inside it when a step starts ignores it until it is out, so a door that shuts on the player lets them walk out and never shoves them.
- **Art**: each wood has its own design in code (16x32 face, window cut clean through the top half, 4 voxel edges with hinges and handle, grain on the ends). Sprites `model_<wood>_door[_n]_{bottom,top}` are 128 voxel props on the 16 grid.
- Testing: `TERRANE_DOOR_LAB=1`, preset `door_lab`, script `docs/workflow/input-scripts/door_swing.input`, unit tests in `door.rs`, `doors.rs` and `player.rs`.
- Not done: a door does not open by itself, has no sound, and the lantern cannot hang on one.

## Enchanting table and its floating book (12 Dec 2026)

The table is a one-state model block like the anvil (`models::TABLE_MODEL`, art in `orvale_core/src/enchant_table.rs`: dark
stone foot and column, red cloth with gold hem and sigil, a diamond on each corner; aim and collider are the 16 by 12 by 16
box). The book above it is not a block: it is a live figure (`enchant_table::rig`, a `terrane_core::anim::Rig` that borrows
the creature joints) posed each frame by `enchant_table::Book` and drawn by `App::tables_draw` (`app/frame.rs`).

- **Finding tables.** The mesher's placed-prop scan calls `PlantContent::placed_more` for each model block in a chunk; the game's
  impl notes tables in `enchant_table::Registry`. The app asks for those within 24 blocks of the camera and checks the block is
  still there through `Collision::block` (the table has a collider, so the real id comes back). No new per-chunk data.
- **Animation** (`Book::step`, pure, tested): opens inside 4.5 blocks and closes past 6 (a gap, so no flicker), 0.9 s with a
  smootherstep ease; closed, it turns to show its cover and squares up as the covers part; yaw chases the player with an
  exponential ease along the short way round; bob, nod and sway are slow sines with a per-table phase; while open one page
  turns every 4 s and the leaves breathe.
- **Cost.** Full detail within 10 blocks, half detail (`Rig::coarse`) to 24, nothing beyond or outside the view. Stress lab
  (`TERRANE_TABLE_LAB=stress`, 106 tables, software GPU): books add 4.3 ms of main-thread time (0.04 ms a book), 0 with
  `TERRANE_TABLE_BOOK=off`. Before the half-detail step it was 8.5 ms. Real GPU not measured.
- **Debug and film.** `TERRANE_TABLE_BOOK=off` draws no books; `TERRANE_TABLE_STEP=<s>` moves them that much per frame so a
  slow headless run can film a smooth open.

## The chest (12 Dec 2026)

`chest` is a model block (the whole chest, lid shut) and `chest_open` is its lidless state (`orvale_core/src/chest_model.rs`, `models::CHEST`). Each is its own one-state group (a group may hold one state per attach). The lid is a live rig on the ARM_L joint, hinged at the back edge, drawn by `App::chests_draw` and eased by `chest_model::Lid`. The app asks the world thread for the swap with `Cmd::SetBlock` before the lid lifts (`LEAD`) and keeps the lid drawn, shut and slightly larger (`COVER`), for `HOLD` seconds after it lands so the swap back lands under it. One orientation: the clasp faces +z.

A burning furnace (`furnace_lit`, and its three turned states) is a plain cube with a light level in the block table; `models::register_lights` marks every table entry with a level (`block::mark_light`), so the light flood treats it like a lantern (`docs/engine/LIGHT.md`).

### Chest facing (12 Dec 2026, follow-up)

The chest has four facings, each shut and open (`models::CHEST`, eight blocks, quarter 0 south, 1 west, 2 north, 3 east = where the clasp points). A placed chest faces the player (`models::chest_for_look`, used in `worker::place_block`). The app asks for a busy or idle state with `Cmd::SetBlock { cell, busy }`; the world thread picks the block with `Kind::busy_block`, which keeps the facing. The live lid is turned by `Lid::pose(quarter)`; the quarter is read from the block when the chest is used (`Hud::chest_facing`). The furnace has a mouth on every side, so it has no facing.

## Chains (16 Dec 2026, rebuilt 17 Dec from Nate's Blockbench models)

`orvale_core/src/chains.rs`: one group of six states. `chain` (item, hangs from above), `chain_floor` (stands on the block below), `chain_wall_e/_w` (run east-west) and `chain_wall_s/_n` (run north-south, held by the block at that end). The click picks the state (`model::choose`). The links are Nate's `chain.json` box for box (three voxels across, one-voxel eye, planes alternating, end bars shared), drawn on voxel column 7 and turned 45 degrees by the prop layer (`chains::place_of`, `Place::turn`, plus a half-voxel offset turned with it so the column sits on the cell's middle). Lying chains are the same column laid along x or z through the MIDDLE of the cell (moved half a voxel up and across by `place_of`); the prop layer turns only about the vertical, so a lying chain is not turned about its own axis. `chains::more_props` adds turned pieces: the standing lantern's knob, the hanging lantern's chain (both from Nate's lantern JSONs, `models.rs` draws the 7-row body and 2-row cap), and a hook in a lying chain over a hanging lantern or chain. `models::supports` is unchanged. Note: a turned prop keeps its faces' shading direction (the shader shades by face index), so the light on turned links is approximate. Lab: `container_lab` views `container_lab_chains*`, `container_lab_chain_close`, `container_lab_chain_hook`.

## Iron bars (17 Dec 2026)

`orvale_core/src/iron_bars.rs`: `iron_bars_block` is a grate built from Nate's multipart model (`iron_bars_post`, `iron_bars_side`, `iron_bars_side_alt`): a middle rod always, and for each side joined to bars or a whole solid cube a rod near that edge, an inner link to the middle rod and half of the crossing link at rows 7 and 8. The inner link is high or low per side from a hash of the cell (Nate's zig-zag or its mirror, now and then the other height or both). Drawn by the prop layer (`placed` gives the middle rod, `placed_more` the rest, links lifted by `Place::dy`). Collision: a shape rule (post and full-height arms) marked `block::mark_undrawn_shape`, a new engine mark that keeps the mesher from drawing a shaped block's boxes. Aim: a model group (free, joins). Recipe unchanged (9 `orvale:iron_bars` to 1, back to 9). Lab: `container_lab` views `container_lab_bars*`.

Placing (17 Dec, Nate): bars stand in any open cell like fences, so they stack on bars. Shift (or crouch) + right-click with a chain on a chain asks `chains::sideways` for the state of the clicked face, held by the clicked chain: off an upright chain's side it lies square to it. `Cmd::Place` carries `sneak`. Only this path counts the clicked chain as support, so breaking it drops the new chain through the usual cascade.
