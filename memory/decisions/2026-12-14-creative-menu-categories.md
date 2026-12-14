# Creative menu: Armor and Equipment split, Special removed, family order

Status: accepted (Nate asked, 14 Dec 2026)

- Tabs: All, Blocks, Decor, Tools, Armor, Equipment, Food, Materials. Special is gone (Ember is a Material).
- Armor = every `Layer::Armour`. Equipment = trinkets (necklace, cloak, belt, gloves), talismans, companions, enchanted books.
- Tools = swords, spears, bow, arrows (plain and tipped), pickaxes, axes, shovels, hoes, fishing rod, shears, buckets.
- Food = wheat, wheat seeds, raw and cooked meat and fish. Cactus, sugarcane, moss, petals and litter moved to Decor.
- Order is data-driven in `gameplay/creative_order.rs`: category, family rank, piece, colour. An unknown name still lands in its category
  (sorted after the known families by name). To place a new family exactly, add it to the table of its category.
- Log states `_x`/`_z` no longer listed (they were duplicate entries of the upright log).
- Tab icons are glyphs: E04B all, E04C blocks, E04D decor, E053 mining (tools), E033 chestplate (armor), E036 necklace (equipment),
  E04F food, E04E materials. Colours from the chat palette.
