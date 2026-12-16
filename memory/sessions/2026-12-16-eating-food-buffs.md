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

## Added (16 Dec, tooltips and creative Food tab)
- Food tooltip: green hourglass "Duration" row (`Content.duration`, drawn in `hud_tip.rs`), "Right click to eat." in yellow bold, no "Three foods" line; edible items read FOOD (cherry said BLOCK).
- Creative Food tab now also holds barley, barley seeds, both flours, both breads, cherry and egg (`creative.rs material_category`, order in `creative_order.rs`). Honeycomb left out (a crafting material).
