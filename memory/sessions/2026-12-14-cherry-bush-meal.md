# Cherry bushes: bone meal, fertilizer, no stage items

## Made
- `cherry_bush::feed`: bone meal 1/3 chance +1 stage; fertilizer 2/3 +1, 1/3 +2; capped at double cherries (Nate, 14 Dec).
- worker `feed_bush` runs first in the Fertilize and BoneMeal uses; a failed bone-meal roll still uses the meal (motes and sound as for crops). A ripe bush refuses it.
- `creative::is_item_state` refuses bush stages, so they leave the creative menu; cherries are the only way to plant.

## Verified
- orvale_core 1090 tests pass (new odds test, 3000 rolls). orvale_game builds; terrane_app worker tests pass.

## Not verified
- In-game use on a bush (no scripted run yet).
