# Gear and trinket slots: four armour pieces, four typed trinkets

Status: accepted (Nate, 7 Dec 2026: "Change the data now").

## Decision
- Armour is four pieces: helmet, chestplate, leggings, boots. The cloak leaves armour.
- Trinkets are four typed slots, named after SkyBlock's accessory slots: necklace, cloak, belt, gloves. Each slot takes
  only its own kind (`Layer::Accessory(Trinket)`). A second trinket of one kind swaps with the worn one.
- The save format goes to version 3. `to_trinkets` moves `equip armour cloak` to `equip accessory cloak`. The loader
  places every armour and trinket piece by its item, so an old `equip accessory N` line finds its slot. A piece that
  cannot be worn goes to the first free bag slot. No saved item is dropped while the bag has room.
- The Seedling Charm is a necklace.

## Touch points
- `gameplay/item.rs`, `profile.rs`, `data.rs`, `kind.rs`, `reforge.rs`, `pipeline.rs`, `item_look.rs`, `hub/mod.rs`
- `save/codec.rs`: version 3, migration step, loader placement, migration test
- `gameplay/slots.rs`: gear slots 0-3 are armour, 4-7 are trinkets (Pack thread's file, index mapping only)
- `terrane_app/src/hud/pack.rs`: the Pack's gear column shows the four armour pieces only (Pack thread's file)

## Open
- The Pack does not draw the trinket column yet, so trinkets cannot be equipped from the Pack in this change.
  A second column in the Pack is the next step.
