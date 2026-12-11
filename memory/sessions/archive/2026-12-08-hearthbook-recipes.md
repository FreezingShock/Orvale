# Hearthbook Recipe Book by skill (8 Dec 2026)

## Made
- Hearthbook Recipe Book reads `recipe::all()` and the saved unlock set; organised by skill plus Carpentry and General.
- Real item icons, craftable counts, locked "Unknown" slots with their unlock material, tooltips with the item icon.
- Wheel scrolling on category pages (two rows visible); `Slot.stack`, `Tip.item`, `Cat::RECIPES`.
- Scripted `scroll` reaches egui menus (`Ui::inject_wheel`).

## Verified
- 1303 unit tests pass (orvale_core, terrane_core, terrane_app, orvale_game); fmt and drift check clean.
- Headless Xvfb + lavapipe captures of Mining, General (top and scrolled), Carpentry; wheel scroll moved the rows.
  Captures in /mnt/project-files/crafting-overhaul/08 to 11.

## Not verified
- Not seen on a real GPU or on the Mac. PC GPU check not yet run for the new pages.
- `terrane_props` tests still do not compile on main (unrelated).

## Next
- PC GPU check of the Recipe Book pages; Nathan's call on the top-left crafting-slot shift-click variant.
