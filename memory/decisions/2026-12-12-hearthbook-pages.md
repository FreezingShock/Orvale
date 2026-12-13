# Hearthbook: Map replaces Waystones, Heirlooms removed, Quests and Calendar reworked, reward pages

Status: Decided (Nate, 12 Dec 2026, thread "Rework the unfinished Hearthbook pages"). Changes the main-page tile list of
`2026/2026-12-06-hearthbook-main-layout.md`; the rest of that decision stands.

## Decision (Nate's words, 12 Dec)
- Waystones becomes **Map** and just opens the map. Heirlooms is removed. Quests is revamped. Companions is revamped to
  work almost like Talismans (next PR). The Calendar is overhauled. Pages get their last submenu (like Collections'
  milestone page getting its rewards page).

## What was built (my calls, listed for Nate)
- Main page rows: 7 (Skills to Companions), 2 (Talismans, Workbench), blank, 3 (Options, Resume, Map). The Map tile keeps
  the "marker" glyph E067 that Waystones had; its sprite is a folded map. A click shuts the Pack and opens the fullscreen
  map (`BookAct::Map`).
- Quests read only numbers that grow (lifetime Collections counts, skill levels), so there is no quest save state and
  nothing to hand in. Done quests add their reward to Hearth XP as a sixth source. No goal reads the Hearth Level, so the
  two never loop. Festival quests open only in their season. 14 quests, six givers; names and numbers are placeholders.
- Calendar: season ribbon (click to view the next occurrence of a season), day grid with a legend, day card with the
  festival's quest link, moon phase strip. Heirloom Seeds left the festival text.
- Reward pages for Collections milestones and skill levels, with step arrows; recipe rows open the recipe viewer and Back
  returns to the reward page. Skill level numbers sit in the header chip because the title face draws 1 as I and 0 as O.
- Yellow "Click to view!" stays a Collections-only hint (Nate, 10 Dec); levels say "Click to see its rewards".
