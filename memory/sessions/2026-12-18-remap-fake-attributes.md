# 2026-12-18 Remap attributes that do not exist

## Made
Nate: no reward may grant an attribute the profile does not have. Collection reward keys remapped: ore_luck -> mining_fortune; harvest_speed, seed_luck -> farming_fortune; wood_yield, sapling_luck -> foraging_fortune; catch_luck -> fishing_speed. Ore Luck is now derived (5% of Mining Fortune) in `pipeline::mining_mods`. Your Profile lines remapped: Damage -> Strength, Knockback -> Crit Damage, Ore Luck removed, Wood Yield/Sapling Luck -> Foraging Fortune, Harvest Speed/Seed Luck removed, Bite Speed -> Fishing Speed, Catch Luck -> Treasure Chance, Line Strength -> Perfect Chance.

## Verified
cargo test -p orvale_core --lib (1366 passed); release build of orvale_game.

## Not verified
Not seen running or on a GPU. Sets, talismans, enchants and Hearth Level already use real `Stat` values.

## Next
`buttons/perks.rs` (Double Crop/Log Chance, Foraging Speed, XP Increase) is the old button-skill system and still has attributes outside the registry; needs Nate's call.
