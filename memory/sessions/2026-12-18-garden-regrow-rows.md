# Garden respawn rows and tree sapling regrow (18 Dec 2026)
## Made
- `thinway::respawn_table(1)` now reads `garden_rules::respawn_table`. Rows added: stone, granite, andesite, snow and the seven ores (Nate 18 Dec: mountain rock and ores respawn; unlock tiers later).
- `garden_rules::regrow_sapling(log, ground)`: a felled unedited layout log standing on sapling-ground leaves its kind's sprout (normal sapling growth then regrows the tree). Wired in worker `break_block` and the swept-log fall loop, only where the respawn table is non-empty (the Garden) and the cell was never edited.
## Verified
- orvale_core garden_rules tests: 6 pass (new: base log leaves sapling, upper logs/non-logs leave none).
## Not verified
- terrane_app does not build on this box (no ALSA headers), so the worker edit was only reviewed; CI is the first compile. Not seen running. Sapling regrow takes the normal ~20 min; a faster Garden rate is a later tuning call.
## Next
- Casual crops, one PR each (rice first). Rich-soil growth wiring.
