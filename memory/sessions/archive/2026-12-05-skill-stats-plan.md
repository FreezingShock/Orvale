# Session: skill stat roster (5 Dec 2026)

## Made
- `docs/plans/skill-stats.md`: 72 stats, 12 per button family across six button families (five skills plus General). Glossary, attribute and gear rules, and button-to-skill links added. Each row has a training source, effect, numbers,
  icon description and flavour. Design rules, icon style, supersedes section for the old pipeline and PR #95.
- `memory/decisions/2026/2026-12-05-skill-stat-model.md`: decision record for the button-line model (D1).
- Closed the stat model decision card with option 0 (the button line is live), on Nate's answer.

## Verified
- Re-read the button primaries in `docs/game/BUTTONS.md` (Sapphire, Grain, Knot, Hardness, Ruby, Pearl) and the old
  action and family names in `gameplay/action.rs` and `stat.rs`.
- Checked the arithmetic of each per-level number against its value at level 20 (for example Quick Swing 0.01 × 20 = 0.2 s).
- No code changed, nothing built.

## Not verified
- No stat is built, drawn or playtested. Icons are descriptions only.
- Combat rows depend on the enemy layer (4.4 in `systems-mechanics.md`), not yet built.
- Lighter Chain changes the cost of every button press, so it needs a playtest before it ships.

## Next
- Add the 72-entry catalogue first (item 1 in section 9 of the plan), then the primaries, then Farming and Foraging.
