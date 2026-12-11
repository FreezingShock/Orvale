# Session: add missing items to the creative menu (2026-12-07)

## Made
- Registered Wood Helmet, Wood Chestplate, Wood Leggings, Wood Boots (tier 1), Twine Belt, Bark Gloves, and the
  materials Honeycomb, Pearl, Wool and Ember. Decision: `memory/decisions/2026/2026-12-07-missing-items-awaiting-numbers.md`.
- Code-drawn icons: `item_look.rs` gives each armour piece, the Belt and the Gloves their own shape, and the four
  materials their own look.
- Categories: Ember is Special in `creative::material_category`. The armour and trinket tabs fill from the registry.
- Collections: the four materials are rows in their own categories; their "not found" entries were removed.
- Rarity: a row each in `MATERIAL_RARITY`.
- Tests: the Armour tab test expects items, and the filled-categories test covers every category.
- Capture script: `docs/workflow/input-scripts/creative_tabs.input` (Armour and Special tabs).

## Verified (and how)
- `cargo test -p orvale_core`: 416 pass. `cargo test -p terrane_app -p orvale_game`: all pass.
- Clippy: no warnings in the touched files.
- `TERRANE_INPUT=docs/workflow/input-scripts/creative_tabs.input`: 2 of 2 PASS. Shots show 4 armour icons and Ember
  on the Special tab (`/mnt/project-files/creative-menu/items_armour_tab.png`, `items_special_tab.png`).
- Headless only (Xvfb, software renderer). Not seen on the PC GPU.

## Not verified
- Nate's PC GPU check on the new icons.
- The new items have no recipes, so they cannot be crafted or dropped yet. That is deliberate.

## Next
- Nate's numbers for armour stats, trinket effects, recipes, drop sources and rarity.
