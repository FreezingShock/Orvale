# Station shift-click (17 Dec)
## Made
- hud::shift_click: with the anvil or enchanting table showing, shift-click on gear in the bag or hotbar picks it for the table (anvil: second piece merges) instead of equipping it (which made it vanish) or moving it between rows.
## Verified (and how)
- Compiled and unit-tested (shift_click tests pass). Hotbar gear still moves to the bag (Nate); bag gear is picked for the table; with a chest or furnace open gear is no longer worn by shift-click.
- Audited by reading: chest/furnace, crafting table (Workbench, normal path), pouch, creative (shift_clear), anvil, enchanting table.
## Not verified
- Compile, CI, behaviour on screen; the audit of other menus is partial (chest/furnace and Pack paths read, unchanged).
## Next
- Check on PC; add a TERRANE_INPUT script for shift-click at the table.
- Trade menu: shift-click gear no longer wears it while trading (same guard as chest). Loom/stone saw/compost bin etc. (villagers/stations.rs) are job-block models with no menu.
