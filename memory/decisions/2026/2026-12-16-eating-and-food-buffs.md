# Eating and food buffs (16 Dec 2026)

Status: Decided (16 Dec 2026, Nate asked for it; reading unconfirmed). Seen only on a software GPU.

Nate (16 Dec): foods can be eaten; three different foods active at once, each with its own duration (5 min steps) and
set of attribute buffs; food icons in rhombus panels beside the hotbar; hold right click to eat (item shoved at the face
several times), or right-click the food in the Pack.

Reading chosen (coordinator's, unconfirmed): up to 3 foods at once, one place per distinct food; eating the same food
again refreshes its timer; a fourth different food is refused with a notice until one ends.

- Table `orvale_core::food::FOODS`: cherry 5m, wheat bread 15m, barley bread 20m, the four cooked meats 10-20m, the eight cooked fish 5-25m. Raw food is not edible.
- Buffs are `Source::Food` parts in `stats::totals` and the attribute breakdown. Saved as `meal` lines (v6 format, no bump).
- Hold right click 1.6 s (4 bites, crumbs), then one item is used (Survival). Pack right-click eats at once.
- HUD: diamonds with the icon, a shade sinking with the time, the clock under it, top right, left of the minimap (Nate, 16 Dec; first they were left of the hotbar because the
  button row fills its right side). Anchored by `hud::meal_rect` to `Hud::map_rect`.
