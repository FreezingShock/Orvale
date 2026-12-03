# Stat and gear loop: direction approved

Status: Decided by Nate, 3 Dec 2026. Design only. Numbers are placeholders for the balance pass.

## Decisions
- Core loop: a press on one of six actions (Chop, Mine, Forage, Fish, Fight, Craft) yields a resource and XP into one
  stat family. Gear multiplies stat levels. Stat levels open richer areas. Full text in `docs/game/STAT_GEAR_LOOP.md`.
- Press rule: a timing ring, Perfect, Good and Miss, a streak of up to +50% XP, and an Auto-press option that never returns Perfect.
- Stats: 50 in 8 families, each a material line: Oak (wood), Iron (metal bars), Honey (flowers and comb), Pearl
  (sea and shell), Elements (ember, frost, spark, gale, stone, tide, shade), Clay (kiln and glaze), Gems, Wool (hearth
  and comfort). Each family is trained by one action. Gems are trained by any press.
- Gear has four layers: tools and weapons (one per action), armour (three pieces and a set), accessories (two slots,
  custom effects), and reforges (one prefix per item, rerolled with Gem Dust).
- Chill is the non-lethal health meter. A full meter sends the player to a hearth to rest, and costs only the streak.
- Seasons end at a harvest festival. Family levels reset to a floor of 10, gear and village stay, and Heirloom Seeds buy perks.

## Why
- Nate asked for stats themed on materials, gems, bars and elements, so each family is one. The cozy incremental
  shape came from the coordinator's loop, which Nate approved.
- A material per family gives each stat a visual home, which the Orvale look can carry without new art.

## Open
- Season length, Chill numbers, ring length, Auto-press default, boss placement and exact tier distances.
- Which of the overlaps are merged: Sap and Heartwood, Strata and Depth, Annual and Schooling, Fire and Mold, Warmth and Padding.

## Revisit when
- A playtest shows two overlapping stats feel the same, or a stat is never noticed (Thorn, Wedge, Throw).
- Lull or Sapphire outpaces the rest of the game.
- Before any code lands in `crates/orvale`: the first build should start with the Oak chain.
