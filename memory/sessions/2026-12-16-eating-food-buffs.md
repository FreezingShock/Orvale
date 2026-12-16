# 2026-12-16 Eating with food buffs

## Made
- `orvale_core/src/food.rs`: food table (15 foods, bread included), `Meals` (3 places, refresh on re-eat, tick), clock text, eating pose.
- `Source::Food` in `stats.rs` (totals, breakdown, colour), `Profile::meals`, food tooltip lines (duration, buff rows).
- App (`app/character.rs`, end of file): hold right click to eat, crumbs (`character_fx::crumbs`), pose through `act_beat`; Pack right click eats (`Hud::eat_request`).
- HUD diamonds `hud::show_meals` beside the hotbar.

## Verified (and how)
- `cargo test -p orvale_core` (1212 pass) and the boundary guard; headless lavapipe scripted run (eat.input): a cooked cod eaten, diamond with 20:00 drawn.

## Not verified
- Real GPU look; the first-person pose and third-person arm (angles are guesses); no eating sound (bite uses the pickup cue)

## Next
- Diamonds moved top right beside the minimap (Nate, 16 Dec).
- `check_drift.sh` reports a painter in `orvale_game/src/menu/book.rs` on main already; not from this change.

## Added (16 Dec, first-person eating)
- Food only, no hand: the food comes to the middle of the view, is shoved at the face for 4 bites, and shrinks each bite (`Beat::view_scale`, new engine field, 0 = no change); crumbs take the colours of the food model's pieces (`character_fx::crumbs`, palette). `TERRANE_EAT_PIN=<seconds>` freezes a meal for captures.
- Seen: headless first person (press R twice) at bites 1 and 4. Not seen: crumbs in flight (software frames are ~0.7 s, crumbs live 0.5 s), motion, real GPU. Cod model reads dark and large; sizes are first guesses.
## Added (16 Dec, tooltips and creative Food tab)
- Food tooltip: green hourglass "Duration" row (`Content.duration`, drawn in `hud_tip.rs`), "Right click to eat." in yellow bold, no "Three foods" line; edible items read FOOD (cherry said BLOCK).
- Creative Food tab now also holds barley, barley seeds, both flours, both breads, cherry and egg (`creative.rs material_category`, order in `creative_order.rs`). Honeycomb left out (a crafting material).

## Added: eating motion v2 (after PC check)
- Food now winds up away from the mouth, then shoves down and in toward the bottom edge on each bite (food.rs `eat_beat`).
- Crumbs are bigger (0.09-0.16), launched from the bitten edge, coloured from the item's top 3 model colours; the last bite throws more.
- Verified: headless capture at a pinned time shows the food at the bottom edge; unit tests pass. Not seen: crumbs in flight (software frames too slow), real GPU.

## Added: eating motion v3 (second PC check)
- Rest is lower (y 0.13) and the shove travels further (0.47), so the food reaches the bottom edge on each bite.
- Crumbs: 54 per bite (90 on the last), sizes 0.14-0.24, life 1.1-1.5 s, colours pushed 35% more saturated.
- Verified: pinned captures show the food low and crossing the bottom edge; core tests pass. Not seen: crumbs in flight, real GPU.

## Added: eating fix 4 (third PC check)
- Crumbs were invisible because `actor.rs particles` drops particles within 0.7 blocks of the eye and fades them out to 2.2. New `Particle::view` flag (terrane_core) skips both; crumbs use it and are sized for ~0.6 blocks from the eye (0.03-0.06).
- Pose: the food now HOLDS low through each chew (phase 0.5-0.78), so a 0.2 s sample finds it down; the old shove peak lasted ~0.06 s. Lower travel is limited by the HUD: the hotbar and vitals plate cover the bottom ~130 px, and pushing further moves the item off-screen.
- Verified: pinned capture shows the food at y 520-620 in the hold. Not seen: crumbs in flight, real GPU.

## Added: crumb size (fourth PC check)
- Near-eye crumbs read as block-sized cubes (60-100 px) once drawn. Sizes cut about 5x to 0.006-0.012 blocks (about 6-26 px depending on distance); count unchanged. Not seen on a real GPU.
