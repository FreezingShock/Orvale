# A JEI/EMI-style recipe viewer in the Hearthbook

Status: Decided (10 Dec 2026, "Add a JEI-style recipe viewer" thread; Nate picked it from his list). Not yet seen on a real GPU or on a Mac.

## Decision
- The Recipe Book tile now opens a search page, not only the skill categories. Search any item; its page has three tabs: **Made** (crafting, smelting, alloying, with a pager), **Used** (what it goes into) and **Raw** (the raw materials of the whole tree, counted in whole runs). Ingredients are clickable and Back climbs the trail. The tile keeps the name "Recipe Book".
- Extras from the mod research (PR #848): favourites (a star, saved as `favourite <key>` lines in the player file, no version bump), "Used" lookups, and the Raw tree as a tab.
- Survival shows only items the player has met (the existing unlock set `Collections::recipes`); locked crafts are counted, not shown. Creative shows all. Smelt, alloy and fuel ways whose keys are not registered items yet (iron_ingot, gold_ingot and others) are left out so a card never names an item with no page.
- "To the Workbench" lays the recipe out on the Workbench grid (the existing `Act::Fill`).
- The options search (#861) lists items under "Recipes"; Enter closes the menus and opens the book on that item. Not offered on the title (no Pack to open there). The list of known items is refreshed at most every 2 s while a search has text.
- The item page's left column is an item card: large icon, rarity pips, skill chip (the skill of the first crafting recipe that makes or uses it), star, and a generated summary line. There is no per-item description text in the game, so the summary is built from the recipes.
- Counts and other numerals use the body font: Marcellus draws 1 as I and 0 as O.

## Engine seams (generic, no game names)
- `Hud.menu_typing`: while true and the book is open, the app swallows every key but Escape, so typing in the search box plays nothing.
- `Act::OpenBook`: close the menus and open the Pack on its book, with the page the game chose.

## Why
JEI and EMI make recipes a lookup (type an item, see how, see uses). The old page was a fixed list per skill, with no way to ask "what is this used for".

## Not decided
Ways whose output has no page (unregistered items) need those items added before they show. The item card could take a 3D preview later.
