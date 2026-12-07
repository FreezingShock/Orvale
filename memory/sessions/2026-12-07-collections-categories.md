# Session: Collections category grid (2026-12-07)

## Made
- `hub/collections.rs`: seven categories (Combat, Fishing, Foraging, Mining, Farming, General, Special). Each collectable has one category. Enchanting and Carpentry are not categories.
- Every item has a tier ladder (`Tier I..V` lines: "Reached" or "N needed"). Unseen items show their real icon greyed.
- `Reward` enum and `Ladder` type: a tier can grant recipes, permanent stat boosts, or both. Data only; nothing applies it yet.
- Collections page: five categories on the top row, two centred below, each with found/total under it.
- Category page: skill icon at top, "Collections > Mining" crumb, items grid aligned top left. Back goes to the Collections grid, Close shuts the Pack.
- `book.rs`: `BookPage::Category(Tile, Cat)`, `PageSpec` (one layout for every grid page), `page_named("cat_collections_combat")`.

## Verified (and how)
- `cargo test -p orvale_core -p orvale_game`: all pass (new tests: every item in one category, unique names, category keys, unseen locked, Category back).
- Headless captures (xvfb, release build): `hud_book_collections`, `hud_book_cat_collections_mining`, `hud_book_skills` (unchanged). Screenshots in /mnt/project-files/hearthbook-pack/collections_*_v1.png.
- Not checked on a real GPU or with a real mouse.

## Not verified / open
- Tier rewards are not applied: recipes do not unlock and stats do not change yet.
- Button-yield items: the category items are the materials the skills give (oak log, sap, sapling, stick, honeycomb, pearl, clay, iron ore, wool, ember, gem dust). Button stats (Grain, Knot, Sapphire) are stats, not items, and are not listed.
- Special holds only Ember. Gilded Maize is not in the game yet.
- Sap and gem dust filed under Foraging and General as noted in the code.

## Next
- Recipe Book category grid (five skills plus General) in a separate PR.
