# Attribute prefixes scale by rarity (8 Dec 2026)

Status: Decided (placeholder numbers, for Nathan to tune)

- Reforge prefixes gain an `Attribute` kind: a list of stat bonuses (`Bonus { stat, by_rarity }`) on one or more
  gear categories. Categories are Weapon (the fight tool), Tool (press and break tools), Armour and Accessory
  (`reforge::Category::of`).
- A bonus is read by rarity, not tier: index 1 Uncommon to 6 Divine, as `Rarity as usize`. The rarity is the piece's
  tier plus one step for its prefix (`rarity::of_gear`), so a tier 3 piece with a prefix is Epic and reads the Epic value.
- Bonuses are reforge parts in `stats::piece_parts`, so they show in the tooltip breakdown and the totals with the
  existing stat rows. They have no gameplay effect yet, as with the other stats.
- Swift and Keen keep their tier-based values and the existing wheels. Weights add per category wheel.
- Break tools can now reforge (they had been refused). Their reforge cost is still empty, as armour's is.
  Open for Nathan: give break tools a cost.
