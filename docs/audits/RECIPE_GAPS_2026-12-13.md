# Recipe gap audit, 13 Dec 2026

Scope: every material and gear piece in `gameplay::data` (69 materials, 174 gear and trinket rows) and every block item,
checked for a **source** (recipe, smelt, drop, world block) and a **use** (ingredient, smelt input, gameplay hook).
Method: a throwaway dump over `recipe::list()`, `smelting::*` and `hub::recipes::source`, then a grep of each key.
Not run in the game. Items other threads own were checked but not changed.

## Missing source (nothing gives it)

| Item | Why it is a gap | Owner / next step |
|---|---|---|
| Honeycomb | Farming collection says "Cut from the hives", quest "Gather 12 honeycomb" exists, but no hive block or drop does. The quest cannot be finished. | PR #1290 adds a Skep family; check it ships a hive. Otherwise ask Nate. |
| Ember | Collection says "A rare drop"; no creature table gives it. | Bestiary drops thread. |

## Fixed here

Wood armour had stats (+5 Health, +2 Defense per piece, plus a 2/4-piece set bonus, all in `stats.rs`) but no recipe; the
`data.rs` comment was stale. Recipes added from any log and sap: helmet 5+2, chestplate 9+3, leggings 7+3, boots 4+2.
PR #1290 (Skep talismans) gives honeycomb no source, so it stays listed.

Source text was missing (the Hearthbook showed no "where from" line) for Water Bucket, Experience Bottle, Redspark Dust and
Enchanted Book. Added to `hub::recipes::source`. New test `every_item_has_a_source_but_the_known_gaps` fails for any
new item with no source, and fails when a listed gap gets one, so the list above only shrinks.

## Dead ends (a source, but no use)

| Item | State |
|---|---|
| Raw and cooked venison, rabbit, and the 8 raw/cooked fish | Cook-only. Nate did not pick "eating" (13 Dec), so left as plain items. |
| Pearl | Fished, collected, quest only. Talisman recipes in #1290 may use it. |
| Hide, antler, wool | Armour, spears, bow, rod have uses. Leather, antler and wool uses belong to other threads. |
| Ember | No source, no use. |
| Sapling, Wheat Seeds, Fertilizer, Bucket, Shears, Arrow, Fishing Rod, XP Bottle, Redspark Dust | Used by gameplay hooks (planting, farming, bow, fishing, enchanting), not by recipes. Fine. |
| Flowers, moss, cactus, pebbles and other natural blocks | Placeable decor. Dyes and carpets belong to the flowers thread. |

Recipe chain check: every recipe ingredient and every smelt and alloy input resolves to a registered item, and every
ingredient has a source (existing test).

## Left alone on purpose

Sugarcane and paper, leather and books, bone and bone meal, antler, fox tail, feathers and arrows, banners and cloth,
talismans, bestiary drops: other threads own these now.
