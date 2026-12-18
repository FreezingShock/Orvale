# Skill level table (Nate's 0-50 curve)
## Made
- buttons::xp_for now reads Nate's table (SKILL_STEP_XP, SKILL_CUMULATIVE_XP, levels 0-50; past 50 the 4,000,000 step repeats up to the old cap of 100). Applies to every skill (Nate: "every skill").
- SKILL_LEVEL_COINS stores the Coins column. The game has no coin currency, so nothing pays it yet.
## Verified
- orvale_core lib tests: 1332 pass, incl. a test against the table's cumulative and coin numbers.
## Not verified
- Not seen running; tier gates and perks still key on level, so they now unlock at higher XP.
## Next
- Stage-based Farming XP and replant deduction follow once the rice PR (#1615) merges.
