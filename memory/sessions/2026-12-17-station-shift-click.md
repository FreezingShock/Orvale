# Station shift-click (17 Dec)
## Made
- hud::shift_click: with the anvil or enchanting table showing, shift-click on gear in the bag or hotbar picks it for the table (anvil: second piece merges) instead of equipping it (which made it vanish) or moving it between rows.
## Verified (and how)
- Nothing compiled: the container lacks the alsa system library, so cargo check could not run. Read through only.
## Not verified
- Compile, CI, behaviour on screen; the audit of other menus is partial (chest/furnace and Pack paths read, unchanged).
## Next
- Check on PC; add a TERRANE_INPUT script for shift-click at the table.
