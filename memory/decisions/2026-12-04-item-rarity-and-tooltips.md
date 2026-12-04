# Item rarity, kind and tooltips (2026-12-04)

Status: Decided (Nathan, 4 Dec 2026: "add dragging slots... also rework tooltips completely, making rarities for every
item... at the bottom of all tooltips with RARE BLOCK or COMMON SWORD"; then "add little sharp outline styled tabs").

- Five rarities, Common, Uncommon, Rare, Epic and Legendary, each with a colour (`theme::RARITY_*`).
- Materials (blocks in the bag) have a rarity each, in `gameplay/rarity.rs` (`MATERIAL_RARITY`). A test fails if a material
  in `data::MATERIALS` has no row. Current rows: Oak Log, Sap Common; Sapling Uncommon; Gem Dust Rare.
- Gear keeps its rule: tier sets the base, and a reforge prefix adds one step.
- The bottom line of every tooltip is RARITY + KIND in caps (`gameplay/kind.rs`). A material's kind is BLOCK. A tool's kind
  is its action's tool: Chop AXE, Mine PICKAXE, Forage SICKLE, Fish ROD, Fight SWORD, Craft HAMMER. Armour is its piece
  (CLOAK, VEST, BOOTS). An accessory is a CHARM.
- Tooltips show no stack count. Their tags are small sharp outlined tabs (tier, action, prefix, material family).
- Pending: when the block registry lands, move rarity and kind onto the block definitions (`blocks.rs`, owned by the
  registry thread) and keep `MATERIAL_RARITY` only as a stopgap.

## Drag and drop rules (same change)

- Drag from the Pack's bag, its hotbar row, the gear slots and the crafting cells. Drop on any of those, or on the
  on-screen hotbar while the Pack is open.
- Bag onto bag: moves into an empty slot, merges the same material up to the stack limit (the rest stays), or swaps.
- Gear fits only its gear slot (armour piece in its armour slot, a charm in the accessory slot). Gear off a gear slot swaps
  only with gear that fits it.
- Crafting cells take the kind of a material from the bag (the bag keeps the stack). Two cells swap kinds.
- A refused drop changes nothing, and the ghost springs back to where it came from.
- The rules are in `crates/orvale/src/gameplay/slots.rs`, pure and tested. The drawing (ghost, spring, pop-in) is in
  `crates/terrane_app/src/hud/mod.rs`. The spring is generic: `crates/terrane_core/src/spring.rs`.
