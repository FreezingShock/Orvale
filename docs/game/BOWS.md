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

Oak Bow: stage 1 (0.35 s) 18 b/s, 6 damage; stage 2 (0.7 s) 24 b/s, 12 damage; stage 3 (1.2 s) 34 b/s, 14 x 1.5 crit,
knockback 4.5.

Each stage is a trade (13 Dec retune; a shot cycle is the draw plus the 0.18 s recovery): stage 1 is quick
spam, about 11 damage a second but 6 per arrow, wide spread, short reach; stage 2 is the steady middle, about 13.6
a second and 12 per arrow, accurate; stage 3 is the best per second (about 15) and per arrow (21 with the crit), with
the most knockback and reach, but slow to fire and slows your walk longest. Before, stages 1 and 2 were both about 11 a second. Gravity 16 b/s squared. Damage is scaled by Strength like a melee hit. Walking is 55% while drawing.

## How an arrow behaves (overhaul, 13 Dec 2026)

- Full draw: past the last stage the whole bow and its arrow sway together (`bow::tremble`, under 0.0045 blocks, two
  slow sines, eased in over 0.8 s). The string is never shaken on its own.
- Release: for the first `arrow::HANDOFF` (35 ms) the hand still draws the arrow sliding off the string
  (`item_forge::bow_loosed`); then the flying arrow appears, starting on the nocked arrow's line and easing onto its
  true flight over `arrow::MERGE_TIME` (0.16 s), turning and growing over the same time. One arrow on screen, no jump.
- A player's arrow that hits a creature stays in its body (`Arrow::on`, head a fifth of a block in) and rides with it.
  When the creature dies or goes, the arrow drops (`drop_loose`), falls, and sticks in the ground.
- Every player arrow in the ground can be picked up by walking over it (`SURVIVE` is 1.0); it stays 90 s. It is the 3D
  arrow in the world and goes into the bag as an Arrow item.
- Skeletons draw the same oak bow through the player's stages up to `skeleton_stage` (0.7 s), hold 0.25 s, then
  loose; a glint at each stage. Their rig has no bow: the app draws the player's own oak bow, `bow_string` and nocked arrow
  in the skeleton's hand (`SKELETON_FIST`, `model::draw_held_fist`), so the draw looks exactly like the player's (preset `mob_skeleton_draw`).
- Third person: the bow turns half about the fist's x (`held_grip`), so the string faces the archer.

## Checks

Presets `mob_bow_side` (the same flights seen side-on: shafts lie along their paths), `mob_bow` (three stages in the air with trails, a stuck arrow, a zombie), `hand_hold_oak_bow`,
`hand_hold_oak_bow__bow_s60` (the draw pose pinned), `hand_hold_oak_bow__bow_s100_rNN` (the release, NN hundredths
after letting go; r0, r2, r3, r4, r6, r9, r13 make the filmstrip), `mob_bow_stuck` (arrows in a zombie and a skeleton,
two fallen in the ground), `combat_bow`, `combat_bow_side` (the same row side-on, strings drawn), `hand_hold_arrow`. Script
`docs/workflow/input-scripts/bow_draw_fire.input` (needs `cheats = true`).

## Fletching, flint and tipped arrows (13 Dec 2026)

- **Arrow** = 1 Stick + 1 Flint + 1 Feather makes 4 (it was cobble and wool while neither existed).
- **Feather**: a bird startled into flight sheds one about one time in eight (`Life::take_shed`, `SHED_CHANCE`), left on
  the ground where it sat. Birds are still scenery you cannot hit, so there is no bird drop table.
- **Flint**: about one gravel break in four gives one, as a Mining bonus row (`loot::MINING_BONUS`; Ore Luck raises it).
- **Tipped arrows**: 4 Arrows + 1 Dye make 4 Tipped Arrows, one kind per dye (16, `bow::ARROWS[1..]`). Head and trail
  take the wool colour and each does `TIPPED_BONUS` (2) more damage. No status effect yet: that is an open question.
- Ammo choice: the player looses the last kind in `ARROWS` the bag holds, so tipped arrows go first and plain ones last.
  A recovered arrow comes back as its own kind (`Arrow::kind`). Skeletons still shoot plain arrows.
- **Stag Charm** (2 Antler + Hide + Gem Dust; Health 10, Defense 3) and **Fox Tail Charm** (Fox Tail + Hide + Gem Dust;
  Speed 3, Fall Guard 8) are Uncommon talismans of their own families. Foxes drop a Fox Tail half the time.
