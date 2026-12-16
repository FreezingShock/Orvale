# 2026-12-16 Eating with food buffs

## Made
- `orvale_core/src/food.rs`: food table (13 foods), `Meals` (3 places, refresh on re-eat, tick), clock text, eating pose.
- `Source::Food` in `stats.rs` (totals, breakdown, colour), `Profile::meals`, food tooltip lines (duration, buff rows).
- App (`app/character.rs`, end of file): hold right click to eat, crumbs (`character_fx::crumbs`), pose through `act_beat`; Pack right click eats (`Hud::eat_request`).
- HUD diamonds `hud::show_meals` beside the hotbar.

## Verified (and how)
- `cargo test -p orvale_core` (1212 pass) and the boundary guard; headless lavapipe scripted run (eat.input): a cooked cod eaten, diamond with 20:00 drawn.

## Not verified
- Real GPU look; the first-person pose and third-person arm (angles are guesses); no eating sound (bite uses the pickup cue); saves do not keep active foods.

## Next
- Wheat and barley bread (PR #1470) are one row each in `FOODS`. Swap the diamonds to the right if Nate wants them there.
- `check_drift.sh` reports a painter in `orvale_game/src/menu/book.rs` on main already; not from this change.
