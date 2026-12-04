# Hearthbook: the central game menu ("the hub")

Status: built, 4 Dec 2026, from the mockup Nathan approved (artifact "Orvale Hub Mockup"). M opens it in the
world; Esc steps back a page, then closes.

- **Hub:** one centred grid, six across, with no group headings. Hearth Level is the one big 2×2 slot; the
  other cells are Profile (the player's dwarf), Skills, Collections, Recipe Book, Quests, Calendar, Waystones,
  Workbench, Storage, Companions, Talismans, Heirlooms, Options and Resume.
- **Pages:** a back chip, a small icon for the page you are on (with its own tooltip), the title and chips.
  The page is a centred grid of icon slots; hovering a slot shows its details.
- **Level tracks:** a skill slot opens that skill's track: 20 levels, reached ones gold, the current one
  pulsing, milestones marked with the skill's icon. Each level's tooltip lists its bonus, stat, unlock and XP.
- **Nothing flat:** slots stand on a shadow step with a gradient face, a lit top line and a shaded foot; the
  edge turns gold on hover, the slot lifts, and a gold bar grows under it. Every sprite (39, in
  `orvale::hub::sprites`) is drawn with a dark outline, a lit top-left edge and a shaded bottom-right edge,
  with no dark box behind it.
- **Tooltips:** a bevelled plate with a gold outer border, an inner lined border and a gold bar down its left
  side. They unroll from the top, fade and slide in (0.2 s), restarting for each slot.
- **Page changes** slide and fade (0.26 s): forward slides in from the right, back from the left.
- **Look:** the sheet is liquid glass (style 1); everything on it is the plate style (style 2).

**Hearth Level** is the one level across the game: Hearth XP from stat levels (10 each), new materials (5),
collection tiers (15) and gear worn (20); 100 XP per level. All numbers are placeholders.

Code: data, sprites and page content in `crates/orvale/src/hub/` (no drawing, tested); drawing in
`crates/terrane_app/src/menu/hub.rs`. Systems not built yet (quests, companions, waystones, heirlooms, the
calendar clock) show their designed content as locked slots. There is no live player profile yet, so the
game shows a fresh one; captures use a sample. Capture presets: `spawn+hub`, `spawn+hub_<page>`,
`spawn+hub_track_<skill>`, with `+tipN` to open slot N's tooltip or `+tiphead` for the header icon.
