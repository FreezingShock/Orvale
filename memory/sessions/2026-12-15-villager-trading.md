# Villager trading and climbing (15 Dec 2026)

## Made
- Hearth Mark coin, trade offers for all 15 trades, stock, Familiar unlock, restock by work (orvale_core villagers/trade.rs, sim.rs).
- Trade menu in the Pack: portrait icon, profession title, scrollable catalogue, slide-in detail, 3-wide condensed catalogue.
- Right-click an employed villager opens it; trades run per frame in app/frame.rs.
- Mobs treat stairs, slabs, fences as solid (climb by step-up); doors open only for villagers.

## Verified (and how)
- orvale_core lib tests 1170 pass, boundary guard passes, release build clean.

## Not verified
- Menu not seen in a capture: in the headless run no villager had claimed a job when the script reached them (walks too slow). Climbing not seen live.

## Next
- PC/GPU capture with villagers_trade.input after claims (wait longer or place a job block next to a Wanderer).
