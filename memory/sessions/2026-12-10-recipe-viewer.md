# Session: recipe viewer (10 Dec 2026)

## Made
- `orvale_core::hub::viewer`: search, Made/Used cards, Raw cost tree, favourites; 10 tests. Favourites saved in the player file.
- `menu/book/viewer.rs`: the Recipes home (search box, Starred chip, categories, results grid) and the item page (tabs, pager, clickable ingredients, star, Workbench chip). Book trail and Back, Esc clears the search.
- Options search hits (`menu/recipe_hits.rs`) jump to an item page. Engine seams: `Hud.menu_typing`, `Act::OpenBook`.
- Captures preset names `hud_book_recipes`, `hud_book_item_<name>` with `+q= +stars +tab= +card=`. Scripts `recipe_viewer.input`, `options_search_recipe.input`. Docs, pitfalls updated.

## Verified (and how)
- `cargo test --release` for orvale_core, orvale_game, terrane_app, terrane_core: all pass. fmt clean (tree.rs drift reverted).
- Headless Linux (Xvfb, lavapipe): both scripts pass (their expects) and every shot was read: home, results, Made/Used/Raw, star, ingredient chain, Back, Workbench hand-off, options-search jump.
- `tools/check_drift.sh` reports only `book.rs:tooltip`, already on main.

## Not verified
- No real GPU (the PC) and no Mac view: look, animation feel, the wheel on a real mouse.
- Cost of `viewer::known` on a big creative list (the options refresh is throttled to 2 s; not timed).
- Typing on a real keyboard (IME, key repeat) in the search box.

## Next
- PC GPU check of the Recipes pages and the options jump (via the coordinator).
- Register unlisted smelt materials (iron_ingot and others) so their cards show.
- A 3D preview in the item card (the card itself is done: big icon, rarity pips, skill chip, summary).
