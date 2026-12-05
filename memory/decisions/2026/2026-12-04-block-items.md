# Block items in the bag (2026-12-04)

Status: Decided. Placement rules came from the coordinator's brief; the Creative rule is the thread's own reading of the
modes. The block source was Nathan's answer on 4 Dec 2026.

- A block item is a bag stack of material whose key is the block's registry name (`cobble`, `grass_tuft`, ...).
  `gameplay::inventory::item_block` decides it. Air and water are never items. Ingredient materials (`oak_log`, `sap`,
  `gem_dust`, `sapling`) are not blocks and place nothing.
- Right-click puts down the block in the selected hotbar key's stack, on the aimed face. Empty hands, gear and
  non-block stacks place nothing.
- Survival: the stack loses one unit once the world confirms the block is down (`Msg::Placed` echoes the bag slot).
  An emptied slot clears. A failed placement uses nothing.
- Creative builds freely: a placement does not use up the stack (`GameMode::stocks_blocks`).
- Adventure and Spectator cannot place (`can_place`, unchanged).
- Plants (cross-shaped blocks) go only in air and only on earth (`Material::Earth` under them). Cubes go into air or water.
- Nothing goes into the player's own body (existing `overlaps_player`).
- The place sound plays when the world confirms the block, not when the button is pressed.
- Where blocks come from (Nathan, 4 Dec 2026, in his own words): breaking a block drops the block itself, or its loot
  table, as an item where it broke. Trunks give logs and leaves give saplings, as before. Other placeable blocks drop
  themselves (`gameplay::loot::material_for_block`). Items within 2.5 blocks of the player fly to the centre of the
  player along a curve, then go into the bag (`hud::Hud::pick_up`). See `memory/sessions/archive/2026-12-04-block-drops.md`.
