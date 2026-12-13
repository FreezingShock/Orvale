# Equipment: three tiers per slot, with stats

Status: Decided (my call in thread "Build talismans and equipment", 11 Dec 2026; numbers are placeholders for a playtest)

Builds on `2026-12-11-talismans.md` (Equipment is the four worn slots, apart from talismans).

## Decision
- Each Equipment slot (Necklace, Cloak, Belt, Gloves) has a ladder of three pieces, tier 1 to 3. The tier sets the
  rarity (Common, Uncommon, Rare) and the model's detail.
- Each slot leans on its own stats: Necklace Health and Intelligence, Cloak Defense and Speed, Belt Strength and the
  gathering fortunes, Gloves Mining Speed and Crit Chance. Higher tiers add a third stat.
- Equipment counts only while worn. Its stats are item lines (`Source::Item`) in the profile breakdown.
- Every piece has a recipe from sourced materials and a reforge cost that grows with the tier.

## Where
- Stats and lore: `crates/orvale_core/src/gameplay/equipment.rs`. Items: `data::ITEMS` (`trinket(...)` rows).
- Models: `crates/orvale_core/src/equipment_forge.rs` (built on `talisman_forge::Build`).
