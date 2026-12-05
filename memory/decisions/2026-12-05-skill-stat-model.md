# The live stat model: stats grouped by skill (2026-12-05)

Status: Decided (Nathan, 5 Dec 2026, answered in the thread "Plan game systems and mechanics").

- **The button line is the live model.** Six skills (Farming, Foraging, Mining, Combat, Fishing, General), each with 12 stats.
  Each skill's first stat is its primary, the stat the button trades (Grain, Knot, Hardness, Ruby, Pearl, Sapphire).
- **The 50 stats in 8 families (PR #95) are superseded.** So is the six-action input (Chop, Mine, Forage, Fish, Fight, Craft)
  and the eight families in `gameplay/stat.rs`. Gear layers and the reforge rules from #95 are kept.
- **Each stat has** a training source, a numbers line, an icon description in flat-palette pixel style, and one line of flavour text.
- Full roster: `docs/plans/skill-stats.md`. Numbers are placeholders for the balance pass.
- Replaces D1 in `docs/plans/systems-mechanics.md`.
