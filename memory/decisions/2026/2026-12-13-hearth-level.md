# Hearth Level: cap 100, steady stat boosts, SkyBlock-order title colours
Status: accepted (13 Dec 2026, Nate's answers in the "Build the Hearth Level system" thread)

- Cap 100. XP from level n to n+1 is 50+n (level 100 = 9,950 XP). Easier than the old flat 100 per level.
- Rewards (`gameplay/hearth.rs`): +1 Health every level; every 5th level a rotating stat (Defense, Strength, Magic Find,
  Intelligence); every 10th a title colour and an emblem (SkyBlock's colour order: white, yellow, green, dark green, aqua,
  dark aqua, blue, pink, purple, gold, red); a Hearth Mark talisman rank at 5/20/40/70/100; Talismans bag room +2 at
  15/35/55/75/95; an Experience Bottle at 5, 15, 25 and on. Soft perks only: nothing existing is locked behind a level.
- XP comes from groups ("Ways to Climb", `hub/hearth.rs`): skill levels by tier (5/10/20/30), stat levels, player XP level,
  collections (found, milestones), recipes learned, first biomes (15), first crafts (3), first kills of each creature (12),
  first catch of each fish (6), quests, gear worn, talismans carried, companion levels. All read from the profile.
- Only the first-time finds are saved (`hearth_find <kind> <key>` lines). The level is derived and cached on the profile
  ledger once a second (`Profile::sync_hearth`); the first sync after a load is silent.
- Hearth Mark: family `mark`, ranks 1-5, no recipe, handed over by level. Its tooltip stats are the rank's base; on top it adds
  0.5 Health per Hearth Level (rank 3 adds 0.2 Defense, rank 5 0.1 Magic Find) through `stats::hearth_parts` (Source::Hearth).
- Not built (waiting on others): Bestiary tier XP (the Bestiary thread adds a group), a chat toggle for the toast.
- Reference: Hypixel SkyBlock's Leveling menu (level screen, Ways to Level Up task groups, Leveling Rewards with feature,
  prefix colour, emblem, stat and bonus pages). Names, art and numbers here are original.
