# Bows and arrows

Nate's ask (12 Dec 2026): a player bow drawn with right-click in three stages, arrows as ammo, a 3D arrow with a trail
and a smooth arc, and skeletons using the same bow item. Decision: `memory/decisions/2026/2026-12-12-bows-and-arrows.md`.

## Add a bow

1. Add a `BowDef` to `BOWS` in `crates/orvale_core/src/bow.rs`: key, name, tier, three `Stage`s (draw seconds, speed,
   damage, knockback, crit, spread), gravity, walking slow while drawn, the stage a skeleton draws to, recipe, colours.
2. Add `bow_item(&crate::bow::MY_BOW),` to `ITEMS` in `gameplay/data.rs`, and a rarity row if it is not Common.
3. Nothing else: the icon and held model come from `item_forge::bow(&look)`, the recipe from the row. A bow that wants its
   own shape adds a pattern to `item_forge.rs` and picks it in `item_look.rs`.

A new arrow kind is a row of `ARROWS` plus a `MaterialDef`, a rarity row and a recipe.

## Where it lives

| Part | Where |
| --- | --- |
| Bows, arrows, stages, `shot` (velocity, damage, knock, crit) | `orvale_core::bow` |
| Flight, hits, sticking, pickup, caps | `orvale_core::creatures::arrow`, `Creatures::shoot`, `collect_arrows` |
| Draw state, loosing, ammo, pickup, reticle | `terrane_app/src/app/character.rs` (section "The player's bow") |
| Draw pose | `combat_moves::BOW_DRAW` (held until the button is let go, like the guard) |
| Icon, held model | `item_forge::bow`, `item_forge::arrow` |

## Numbers

Oak Bow: stage 1 (0.35 s) 18 b/s, 6 damage; stage 2 (0.75 s) 24 b/s, 10 damage; stage 3 (1.2 s) 34 b/s, 14 x 1.5 crit,
knockback 4.5. Gravity 16 b/s squared. Damage is scaled by Strength like a melee hit. Walking is 55% while drawing.

## Checks

Presets `mob_bow_side` (the same flights seen side-on: shafts lie along their paths), `mob_bow` (three stages in the air with trails, a stuck arrow, a zombie), `hand_hold_oak_bow`,
`hand_hold_oak_bow__bow_s60` (the draw pose pinned), `combat_bow`, `hand_hold_arrow`. Script
`docs/workflow/input-scripts/bow_draw_fire.input` (needs `cheats = true`).
