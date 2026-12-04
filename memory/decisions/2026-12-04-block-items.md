# Block items in the bag (2026-12-04)

Status: Decided (placement rules from the coordinator's brief for this thread; the Creative rule is the thread's own
reading of the modes, see below).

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
- Open question, not decided: nothing in play yet puts a block stack into the bag. Breaking gives only logs and
  saplings (`gameplay::loot::material_for_block`). Until a block source exists, placing can be tested only through the
  bag, for example in tests.
