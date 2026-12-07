# Missing items registered, awaiting Nate's numbers

Status: accepted (Nate's go-ahead, relayed by the coordinator, 7 Dec 2026). Code on branch claude/creative-missing-items.

- Every item the creative menu lacked is now in the registry: four basic armour pieces (Wood Helmet, Wood Chestplate,
  Wood Leggings, Wood Boots, tier 1), the Belt (Twine Belt) and Gloves (Bark Gloves) trinkets, and the collection
  drops Honeycomb, Pearl, Wool and Ember (`data::MATERIALS`).
- Necklace and Cloak already had items (Seedling Charm, Hearth Cloak), so no new ones were added for those slots.
- Each new item has a code-drawn icon (`item_look.rs`). Armour pieces each have their own shape. Belt and Gloves have
  their own shapes. The Hearth Cloak keeps the charm icon.
- No stats, no effects and no recipes yet. Every new gear entry has empty `recipe`, `reforge_cost` and `effects`.
  Every recipe ingredient still needs a drop source, so no recipe uses these items yet.
- Collection rows: Honeycomb, Pearl, Wool and Ember moved from the "not found" list into the materials rows, so
  they are collectable and counted. Pearl sits in Fishing, Wool in Farming, Ember in Special.
- Rarity: Honeycomb Uncommon, Pearl Rare, Wool Common, Ember Epic (placeholders until Nate's numbers).
- Awaiting Nate's numbers: armour stats, the trinket effects, the recipes and drop sources, and the rarity levels.
