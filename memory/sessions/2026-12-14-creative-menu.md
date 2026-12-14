# 14 Dec: creative menu overhaul

## Made
- Armor and Equipment tabs, Special removed; food, arrows, buckets, plants re-homed (see decision 2026-12-14-creative-menu-categories).
- `creative_order.rs`: grouped order (wood sets, stone sets with slab/stair/wall, armour sets, bow then arrows, colours in dye order, raw before cooked).
- Search lists names that start with the text before names that only contain it.
- Tab icons are glyphs now; five new glyphs E04B-E04F. Script `creative_categories.input`.
## Verified (and how)
- `cargo test -p orvale_core --lib`: 1078 passed, new order tests included.
- Headless run (lavapipe, `creative_categories.input`): 11 of 11 expects pass, before and after shots in /mnt/project-files/creative-menu/.
## Not verified
- Real GPU look of the glyphs; Mac. Glyph shapes are my first drawings: Blocks cube and Decor flower are the weakest.
- No bug found in tab clicks, search focus or scroll in the headless run; wheel scroll and drag not re-run by this thread (existing scripts cover them).
## Next
- Nate to judge the five new glyphs. Wheat growth stages still show as Blocks items; hide them if he wants.
