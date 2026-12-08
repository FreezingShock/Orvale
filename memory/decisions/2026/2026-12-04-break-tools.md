# Break tools: pickaxe, axe and shovel in three tiers (2026-12-04)

Status: Decided

**Status: Decided** (4 Dec 2026, thread "Add tools with break power", from Nathan's pick of tools and break power).
Numbers are first picks, not tuned by eye. The tiers and the ore gate follow the ore data already in `blocks.rs`.

**Why:** ores already needed a "tier" that nothing could meet, and breaking had one flat power of 0. Tools give the
drops and placing a reason to exist.

**Decisions**

- **Three classes, three tiers.** Pickaxe (`Tool::Pick`), axe (`Tool::Axe`), shovel (`Tool::Shovel`), each at tier 1 wood,
  2 stone, 3 iron: nine items in `gameplay/data.rs::ITEMS`, built by `breaker()`. Their layer is the new `Layer::Break(Tool)`.
- **Each block has one best class**, from its material (`terrane_core::registry::Tool::for_material`): stone and metal
  pick, wood and leaves axe, earth and sand shovel, glass, plants and water none. A definition can still set `tool`.
- **Speed.** A tool of the block's class breaks it `2 x tier` times faster (wood 2x, stone 4x, iron 6x). Any other tool,
  or bare hands, takes the hardness in seconds (unchanged from before).
- **Gate.** A block with a `power` (the ore tier) needs a tool of its class at that tier or better. Coal needs a wood pickaxe,
  iron ore a stone pickaxe, gold ore an iron pickaxe. Bare hands and the wrong class cannot break it, in any mode but Creative.
- **Stone stays breakable by hand.** The breaking rules (2026-12-03) said bare hands break everything with a hardness. Stone
  keeps that and is simply faster with a pick. Making stone need a pick is one change: its `power`.
- **The break tool is the selected hotbar stack.** `breaking::held` reads it each frame; nothing else in the hand counts.
- **The Oak Axe is not a break tool.** `oak_axe` is a Chop press tool in the stat and gear loop (`Layer::Tool(Action::Chop)`).
  The wood axe breaks blocks. Both are called "axe"; the names are the only link.
- **Break tools never worn and never reforged.** `Layer::Break` is refused by the equipment slots (`EquipError::NotWearable`),
  and `reforge_with_roll` refuses it, since no reforge prefix acts on blocks yet.
- **Recipes are placeholders** from existing materials (`oak_log`, `sap`, `cobble`, `iron_ore`). The crafting thread owns the
  rows; it said it will add `stick`, which the handles should move to.
- **Look.** Bag slots and the drop model colour a break tool by its tier's metal (wood, stone, iron). Its tooltip says
  "Faster on stone blocks: 4x" and carries the tier and the class.

**Not decided yet:** whether tools wear down; whether a break tool gets a reforge prefix; tool sprites (the shovel borrows the
"paddle" sprite); whether the hand shows the held tool (it does not yet).
