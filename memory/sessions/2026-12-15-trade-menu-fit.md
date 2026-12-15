# Trade menu fit and plates (15 Dec 2026)

## Made
- Trade detail docks as a tall panel beside the Pack when the screen has room (else the old in-well split, now compact and clipped): names shrink to fit, give/get rows ellipsize, held count right-aligned, Familiar/Sold out ribbon moved off the item.
- World name plates hidden while the Pack is open and when a wall stands between the eye and the head.
- villagers_trade.input follows the working PC steps (place bin for a Wanderer, wait 45 s, face at 4.5). Capture aid TERRANE_TRADE_HIRE=1 hires the villager spoken to as a Smelter.

## Verified (and how)
- Headless capture with TERRANE_TRADE_HIRE: catalogue + docked detail, nothing clipped. Villager tests and boundary guard pass.

## Not verified
- GPU look; plates-through-walls only reasoned (occludes_at march).

## Next
- The Pack header reads "Creative" over the trade menu; the Station face title should show instead.

## Also in this PR: Growers farm
- Growers walk the village crop rows, strokes reap ripe crops and resow (Event::Reap -> Cmd::Reap). Test a_grower_walks_the_field_rows_and_reaps. Not seen running (headless walks too slow).
- Pack header reads "Trade" over the trade menu.
- Nate 21:07: offer tooltips show the cost and yellow hint lines; right-click trades one, shift right-click trades all (up to 64, stops at the first refusal). Docked panel 280 wide and sized to its content (no blank space). Captured headless.
