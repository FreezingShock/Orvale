# The live stat model: stats grouped by skill (2026-12-05)

Status: Decided (Nathan, 5 Dec 2026, answered in the thread "Plan game systems and mechanics").

- **The button line is the live model.** Five skills (Farming, Foraging, Mining, Combat, Fishing) and six button families (those five plus General), each button family with 12 stats.
  Each button family's first stat is its primary, the stat the button trades (Grain, Knot, Hardness, Ruby, Pearl, Sapphire).
- **The 50 stats in 8 families (PR #95) are superseded.** So is the six-action input (Chop, Mine, Forage, Fish, Fight, Craft)
  and the eight families in `gameplay/stat.rs`. Gear layers and the reforge rules from #95 are kept.
- **Each stat has** a training source, a numbers line, an icon description in flat-palette pixel style, and one line of flavour text.
- Full roster: `docs/plans/skill-stats.md`. Numbers are placeholders for the balance pass.
- Replaces D1 in `docs/plans/systems-mechanics.md`.
- **Terms (5 Dec, same thread):** "skill" is one of the five gameplay skills. "Button family" is one of the six buttons, General included.
  Attributes are derived values (body and effect); stats are trained numbers. Gear grants attributes only while held, worn,
  equipped or carried, as set out in `docs/plans/skill-stats.md` section 1a.
