# Bows and arrows (12 Dec 2026)

## Made
- `orvale_core::bow`: data-driven bows and arrow kinds (one Oak Bow, one Arrow), `shot()`, stage and pull helpers, tests.
- Items: `Layer::Bow` (every exhaustive match updated), `bow_item`, arrow material, recipes (bow: 3 sticks + 2 wool; 4
  arrows: stick + cobble + wool), rarity, forge icons and held models (`item_forge::bow`, `arrow`).
- Arrows: `creatures::arrow` now has owners (skeleton or player), per-arrow damage, knock, crit, gravity; player arrows hit
  the first creature, 50% survive and can be picked up; caps 24 skeleton and 32 player arrows. Skeleton shots read the bow
  row, so their numbers are unchanged. Trail motes now fill the previous tick, never ahead of the head.
- App: right-click draws (`BOW_DRAW` held pose, 3 stages, glint per stage, walk slowed), release looses, reticle with
  closing ticks and three pips, "No arrows to draw" notice, pickup on walking over arrows. Code in `app/character.rs`
  (a new app file naming the game fails the boundary guard).
- Presets `mob_bow`, plus the existing `hand_hold_*` and `combat_bow` work for the new items; script `bow_draw_fire.input`.

## Verified (and how)
- `cargo test --release -p orvale_core` 947 pass (new: stages, shot, player arrow hit, skeleton ignores creatures, stage
  ordering, pickup, cap); `terrane_core` incl. boundaries pass; `terrane_app` 346 pass.
- Scripted run (lavapipe, seed 7): tap too short keeps the arrow (8), a full draw looses one (7), reticle visible.
- `mobbench` before/after, same box: night fight 5.7 -> 5.1 us, 48 sheep 11.5 -> 10.7 us (noise; no cost).
- Screenshots in /mnt/project-files/bows/.

## Not verified
- Nothing seen moving at a real frame rate; the smooth flight rests on the tick-interpolation the skeleton arrows already
  use. No GPU check. Draw pose and reticle are first guesses; third person draw looks plain.
- No sound for the draw or pickup (only the existing BowShoot on release). No arrow in the hand while drawing.
- Mac not built here.

## Next
- Nate's answers on the open scope defaults (pickup rate, recipes, crit numbers); a feel pass on a GPU.
- Nocked arrow in the hand, draw and pickup sounds, enchants for bows, more bows (one table row each).
