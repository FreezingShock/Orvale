# Session: Recipe Book category pages (2026-12-07)

## Made
- `hub/recipes.rs`: six recipe categories (Combat, Fishing, Foraging, Mining, Farming, General). Enchanting and Carpentry are not categories.
- Recipe Book grid in two rows of three. Category pages show the skill icon, a "Recipe Book > Name" crumb, and recipes from the top left. Counts sit in the tooltips.
- Each recipe's tooltip lists where its ingredients come from (`source`). A test requires every ingredient to have a source.
- The three unfound recipes (Honey Sickle, Pearl Rod, Mossweave Vest) stay greyed with what reveals them.

## Verified (and how)
- `cargo test -p orvale_core -p orvale_game`: pass, including `every_recipe_ingredient_has_a_drop_source`.
- Headless xvfb captures: `hud_book_recipes`, `hud_book_cat_recipes_foraging`. Screenshots in /mnt/project-files/hearthbook-pack/recipes_*_v1.png.
- Merged as PR 432. Not checked on a GPU or with a real mouse.

## Not verified / open
- Collection tier rewards (recipe unlocks, permanent stats) are data only. Nothing applies them, and no recipe is gated yet.
- Recipe tooltips do not show a station or level requirement yet. Nate's answer to that question is not recorded.
- The original branch could not be force-pushed, so the Recipe Book shipped from `claude/recipe-book-179660304822536`.

## Next
- Apply `collections::Reward` on tier reach, once the reward pass starts.
- Decide the recipe station and level requirement text.
- Gilded Maize (Special) once it exists in the game.
