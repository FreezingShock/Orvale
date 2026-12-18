# Farming crops get their own collection ladders (18 Dec 2026)
Status: accepted (Nate, 18 Dec)

- Wheat, barley, carrot, potato, wheat seeds, sugarcane and cactus use the reference table's thresholds and +4 XP per tier;
  barley uses wheat's. Everything else keeps the 5 tiers [10, 40, 150, 400, 1000] and 5 XP.
- Rewards are Orvale's own: recipes that exist on main, Farming Fortune stats (crop_yield, harvest_speed, seed_luck), and
  `Reward::FarmingXp` where the reference had Farming XP (carrot, potato, cactus IX; sugarcane III and VII). Amounts are the reference's.
- Rice and mutton are not collectables on main, so they have no ladder yet. Add a row to `collection::tiers_for` when they land.
- Code: `gameplay/collection.rs` (`tiers_for`, `tier_of`, `hearth_xp_for`, `Reward::FarmingXp`).
