# Button tiers follow skill-stats 1c; level tracks as data

Status: Decided (placeholder numbers, for a playtest)

- Tier n gains n primaries per press and costs 5 n. Tier 2 opens at skill level 3, tier 3 at 8, tier 4 at 14
  (`docs/plans/skill-stats.md` section 1c, 5 Dec). This replaces the #325 table (gain x5/x25/x125, opens at 10/25/50).
- Stat rows open in groups: 4 at level 1, 6 at 2, 7 at 3, 9 at 5, 11 at 8, 12 at 12. Level 0 opens none.
- Combat rows stay locked until enemies exist (`tracks::ENEMIES_BUILT`).
- Unlocks never close.
