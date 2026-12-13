# Stairs

Status: as of `main` at c7b50cf (10 Dec 2026). Facts checked by reading the code. Not seen on a GPU or a Mac, and the
collision feel in play is not checked.

## What a stair is

A stair is a full half-cell slab plus a step on the other half. The step is a quarter, a half or three quarters of the
cell's footprint. The game turns a cell's facing, half and neighbours into one shape, then into voxels (for drawing) and
boxes (for collision).

## Where the code is

- **Shape rules and geometry:** `crates/orvale_core/src/stairs.rs`. It has no block ids in its rules: the functions take an
  id and a neighbour lookup.
- **Conventions** (from the module comment): `facing` is the direction of the low front. `half` is `Bottom` or `Top`
  (upside down). The step is the back half of the cell, a quarter of it (an outer corner), or the back half plus one side
  quarter (an inner corner).
- **Shape rules** follow Minecraft's `getStairsShape`: a perpendicular stair in front makes an inner corner, one behind
  makes an outer corner. A stair of the same facing and half on the far side of the neighbour breaks the rule.
- **Functions:** `stair_of(id)` gives the material and state of a stair block; `stair_id(material, state)` makes one;
  `shape_at(id, neighbours)` gives the shape; `to_boxes` and `collision_rule` give collision; `item_boxes` and
  `item_voxels` give the item and drawing shapes; `register_shapes()` registers them at start.
- **Used by:** `crates/terrane_app/src/worker.rs`, `crates/terrane_app/src/capture.rs`, `crates/orvale_core/src/item_look.rs`, `crates/orvale_core/src/village.rs`,
  `models.rs` and `gameplay/creative.rs`.
- **Recipes:** every stair material in `STAIR_BASES` gets its recipe (`RECIPES.md`).

## Recent fixes

- Step-up refused small climbs from a standstill: `step_up` in `crates/terrane_core/src/player.rs` required a gain of 1e-4 in squared distance, so a body at rest at a riser (about 5 mm per frame) never climbed a stair. The gate is now 1e-9. `crates/orvale_core/tests/stair_walk.rs` covers straight, diagonal and inner-corner climbs and that all 8 states have two boxes.
- Mirrored corner stairs were fixed in #905.
- The stair PRs of 10 Dec had a stale-main merge problem, recorded in the retro (`docs/workflow/retro.md`).

## Not verified

- The look on the PC and the Mac (GPU). Capture the stair corners at a close view.
- Collision in play: the game once read every stair as a full stone cube (the chunk bits only kept real ids for single-box blocks). Fixed in the game path (`Bits::from_chunk`), with a test. The scripted check `docs/workflow/input-scripts/stairs_walk_up.input` has not passed: the cloud box ran at about 2 fps under xvfb and its walk distances were not reliable. Run it on the PC.
- Whether the block-id widening (u8 to u16, the memory note from 8 Dec) changed anything for stairs. Check
  `crates/terrane_core/src/ids.rs` before you add a new stair material.

## Next improvements

- A stair capture preset that shows the inner and outer corner, both halves, and the item in the hand.
- A test for the collision boxes at each corner (the rules are tested; the boxes at play are not).
