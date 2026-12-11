# Session: creative menu item list (2026-12-07)

## Made
- `crates/orvale_core/src/gameplay/creative.rs`: the creative menu's item list, built from `catalog::all()`. Categories
  (Blocks, Decor, Tools, Armour, Trinkets, Food, Materials, Special) and `items()`. Shared lookup for the menu and `/give`.
- Gear category is an exhaustive match on `Layer`, so a new layer must be placed.
- Mockup v2 of the menu (not in the repo): /mnt/project-files/creative-menu/mockup_v2.png.

## Verified (and how)
- `cargo test --release -p orvale_core creative`: 5 pass, including "every registered block, material and gear piece is listed".
- `cargo test --release -p terrane_core`: 180 pass.

## Not verified
- No UI yet. The menu itself is not built; nothing has been seen running.
- Armour category is empty: no armour piece is in `data::ITEMS`. Needs content.
- Decor and Food are tagged by name (flowers, plants, lantern, sapling = Decor; wheat block and Grain = Food). Tags are a first pass, Nate may move some.
- Nate has not answered how the menu opens (decision card posted).

## Next
- Nate's answers on open key, layout and category list, then the Pack tab.
