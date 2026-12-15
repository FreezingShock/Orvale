# 2026-12-15 Character select: five races (foundation)

## Made
- `orvale_core::race`: five races (Delver Mining, Forgewright Carpentry, Warden Combat, Elder Farming + Enchanting,
  Tidewalker Fishing + Foraging). Each has a skill colour (hub accent), strong flat buffs, a starting kit (hotbar gear)
  and a starting pouch, lore, and an idle animation name for the character screen. `give_kit` fills a new bag.
- `character::Kind::Tidewalker`: the fifth dwarf (teal oilskin hood, creel and net, braid, wading boots).
- `Profile.race` and `Profile.name`, saved as `race <kind>` and `character <name>` lines (additive, no version bump).
  `stats::Source::Race` and `stats::race_parts` add the buffs to totals and breakdowns.
- The `dwarf_lineup` capture shows all five.

## Verified
- cargo test -p orvale_core: all pass (new: kit keys resolve, one race per kind and per skill colour, buffs in totals,
  race and name survive a save). Built orvale_game on Linux. Headless capture `dwarf_lineup`: five dwarves, Tidewalker
  reads clearly on the right. Not seen on a real GPU.

## Not verified
- Nothing chooses a race yet (no screens). Several buffed stats have no gameplay consumer yet (see 14 Dec attribute-refine).

## Next
- Forge hall zone far from spawn, cinematic camera, select and creation screens, `/admin structure character_select`.
