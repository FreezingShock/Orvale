# Misc attributes tile and per-skill Wisdom

Status: accepted (Nate, 11 Dec 2026, thread "Rework attributes and add Misc button").

## Decision
- Misc is its own Your Profile tile, not part of the 3 by 2 skill grid. It sits left of the grid, centred on the seam
  between the two rows, and opens its own subpage (`BookPage::Misc`, `attrs_misc`).
- Misc holds Speed, Magic Find, Respiration, Pressure Resist and the seven Wisdom rows (Combat, Mining, Foraging,
  Farming, Fishing, Enchanting, Carpentry). Wisdom icon is E056, colour Dark Aqua.
- Swing Range is White.
- Display only: nothing new feeds the totals except Respiration's base of 30.

## Notes for later
- Fishing Speed is also Aqua/Dark Aqua territory; the Dark Aqua Wisdom rows and Fishing Speed (Aqua) are not yet resolved.
- Wisdom is not yet tied to XP gain. `XpGain` (set bonus) still stands for the old single Wisdom.
