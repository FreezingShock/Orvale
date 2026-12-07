# Model blocks: one id per state

Status: Decided (Nathan asked for 3D lantern blocks with floor, ceiling and wall states, 7 Dec 2026).

- Each state is its own block id; the first id of a group is the base item, floor state and drop. Appended at the end of `DEFS` so saves (by name) stay valid.
- State ids are prop blocks: the body walks through them, the mesher treats them as air, light passes. Targeting uses the model's box.
- The state follows the clicked face and what supports it; unsupported lanterns fall and drop the base item (cascade, across chunk borders).
- Models are fine voxels on a 16 grid, code-generated, wall states are one model rotated.
- Worldgen uses `SpawnContent::state_block`; coarse LOD cells skip state blocks.
- Lighthouse lamp room became a glass shell with one floor lantern (the old lantern ring sat on logs).
- Village: lanterns on eaves, walls beside doors, smithy beam, market awning and a simple post lamppost (fences later). None on logs.
- Details: docs/engine/MODEL_BLOCKS.md.
