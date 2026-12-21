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
