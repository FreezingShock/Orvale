# Spawn on mainland; desert ground is sand

Status: accepted (Nate, 11-12 Dec 2026, via coordinator)

- Where the origin is sea (under 50% dry in a 96-block disc), the spawn plaza moves to the nearest site that is at least
  75% dry with ground 8+ above sea. Searched outward in rings, fixed order, up to 640 blocks. Origins that are at least
  50% dry keep the origin (seeds 1, 7, 99, 2026). `plan::spawn_site`.
- No hand-picked sites, no lifted islet plateau.
- Inland desert ground is the Sand block (Nate's answer to "deserts aren't grass"). The shore-sand guard
  `sand_above_the_sea_is_always_near_water` allows sand inland on desert only.
- Village paving-cell test samples world-grid cells (coarse cells are world-aligned); its checks are unchanged.
