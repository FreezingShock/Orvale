# Garden market stall (21 Dec)
## Made
- `garden_layout/market.rs`: timber stall with striped wool awning, counter (hay and barley bales, flower pots), back shelf, lanterns, flower boxes, cobbled apron. Site (-14, 170) facing east onto the avenue (site plan, PR 1789); `Kind::Market` in buildings.rs.
- Keeper "Tobin" (`Post`, `Role::Stall`, job Cook, stands behind the counter). `trade::STALL` buys wheat, barley, rice, corn, carrot, potato, cherry for Marks and sells seeds, flower pots, lantern; deep offers hay bale, sunflower. `trade::offers_for` and `Villagers::is_stall` route the menu and `trade_once`.
- Placement is provisional: the site-plan thread (`docs/game/GARDEN_SITE_PLAN.md`) may move `X`, `Z`, facing. The audit test checks every site's +-14 box against the site's floor, so a stall near the Grower homestead (24,172) fails; (16,198) passes.
## Verified
- `cargo test -p orvale_core --lib -- garden_layout villagers` passes (incl. new `stall_offers_name_real_items`); `orvale_game` builds with ALSA libs; headless snap captures in /mnt/project-files/garden-market/ show the stall and keeper.
## Not verified
- The trade menu on the stall was not opened in play; GPU check pending; prices are my guesses.
## Next
- Move to the site-plan origin; menu check with TERRANE_TRADE_HIRE-style script; later crop quality hooks.

## Brief (site plan follow-up)
- Story: Tobin runs the town's one stall by the avenue, a short walk north of the plaza; growers sell him the harvest.
- Palette: spruce log posts, plank counter, red and white wool awning, cobble apron, potted flowers on full plank planters, lanterns.
- Interior: keeper's cell (0,-1) clear, counter row at dz 1, bales and pots on the counter, back shelf with two lanterns.
- Moved to the site plan's box (-14, 170) facing east. Two fixes it forced: `building_cell_inner` returned `None` for the whole loop when one site's floor was above the cell (now `continue`), and the audit judges each column against the nearest site's floor only. Flowers are potted, per the brief.
- `tools/snap_site.sh` was not in my tree; checked with `tools/snap.sh` views in /mnt/project-files/garden-market/ (front, ang, top, back).

## Trade script (coordinator ask)
- `docs/workflow/input-scripts/garden_market_trade.input`: entry as the barn script, stand at the counter, talk to Tobin (choice 2), sell 24 wheat for 2 Marks, buy 8 wheat seeds for 1 Mark. Headless run: all 6 count checks PASS (screens in /mnt/project-files/garden-market/). Talk box now labels him "Market stall" (was "Cook"); the Trade menu header still says the job name "Cook". Offer pixel positions (583,335) assume the 1280x720 headless layout; the PC run should confirm.

## Follow-up (PR after 1785 merged)
- #1785 squash-merged before my last push, so the trade script and the talk-box label went into a second PR. Trade menu header now says "Market stall" (`TradeView.stall`). Headless run of garden_market_trade.input: 11 PASS, 0 FAIL.

## Follow-up: name plate and trade script
- The world name plate over Tobin now reads "Market stall", like the talk box and trade header (it read the job, "Cook").
- `garden_market_trade.input` holds Digit2 after the dialog has faded in; this version passed every check on the PC GPU.
- The plate change is compiled only, not seen running.
