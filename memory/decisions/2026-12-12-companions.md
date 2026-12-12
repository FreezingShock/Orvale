# Companions: reworked like Talismans, one at your side, levels and perks

Status: Decided (Nate, 12 Dec 2026, thread "Rework the unfinished Hearthbook pages": "pets is revamped to be like the
talismans almost"). Replaces the placeholder Companions list (six locked critters, "Feed a wild critter").

## What was built (my calls, listed for Nate)
- Companions are their own item type (`Layer::Companion`), like talismans. 12 of them, two per skill (General, Foraging,
  Mining, Farming, Fishing, Combat), Common to Legendary, each a code-built voxel critter.
- The Companions pen reuses the Talismans pouch (no slots, sorted rarest first, shift-click or drag in and out). The
  pouch moves are now generic over `Profile::pouch` (Talismans or Companions), set by the page being drawn.
- The "almost": only ONE companion counts, the one at your side, picked by clicking it in the pen. A companion in the
  Pack lends nothing (a talisman does). The first one put in comes along by itself.
- Levels 1 to 50, fed by the skill XP of every press in its skill (General: every skill) while it is at your side.
  Rarer ones need more XP (x1.25, x1.5, x2, x3). Stats grow evenly to their level-50 value; two perks per companion
  add a stat at levels 10 to 40. XP is kept per companion key, so a level survives leaving the pen.
- Pen starts at 6 places; upgrades of 3 later (the Hearth Level 12 milestone text names it; not wired yet, like the
  Talismans bag upgrade).
- Source until creatures exist: a Workbench recipe of "favourite treats" from materials that already drop.
- Not built: a companion following you in the world (entities phase, PRIORITIES.md order).

## Open for Nate
- Numbers (stats, perk levels, XP curve, start capacity) are first-pass balance.
- Whether companions should come from wild critters once entities land (then the recipes go).
