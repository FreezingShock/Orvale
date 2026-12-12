# Block menus: crafting table, anvil, enchanting table

Status: Decided (Nate's ask of 12 Dec 2026, thread "Add crafting table, anvil and enchanting table"; the design calls are the thread's)

## Decision
- A right-click on a station block opens its menu (`Hud::use_block`). Crouching with a block in hand builds on it instead.
- One sheet, one more face: `Face::Station` shares the creative face's well and tween, so the Pack morphs to it the same
  way. The well draws the block menu while `Hud::station_shown` is set, the creative grid otherwise. The face has no
  header button: only the block opens it. E returns to the inventory, Esc closes.
- Crafting table = the Hearthbook's Workbench page (`book_jump = "@workbench"`), no new UI.
- Anvil = reforge for now (pick gear from the bag, pay the item's reforge cost, reroll its one prefix). Gear with no
  listed reforge cost pays 1 Gem Dust (`ANVIL_FEE`), so a reroll is never free. Repair needs durability and rename needs
  a name on gear; neither exists, so neither is built. Combine is the enchants thread's (`AnvilJob`).
- Enchanting table = a shell. `station::enchant_offers`, `enchant_cost` and `enchant` are empty hooks the enchants
  thread fills (their core: `gameplay::enchant`, PR #1041). The menu draws rows, a level picker, the cost and a button.
- The blocks are plain cubes with their own pixel art, appended after every other block (ids 412 to 414).
  A model shape (a real anvil, a three-quarter table) is a follow-up on the model-block system.
- Chests and furnaces still open nothing: `containers` has the rules, no panel.
