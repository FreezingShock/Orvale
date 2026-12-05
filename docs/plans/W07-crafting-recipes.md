# W07: Crafting and the Recipe Book

Wave 2. Goal: crafting is honest about counts and every recipe can be made in the real game. #299 made the grid hold real
counts. This finishes the rest.

## Owns
- `crates/orvale/src/gameplay/recipe.rs`
- `crates/orvale/src/gameplay/data.rs` (recipe rows only)
- `crates/terrane_app/src/hud/craft.rs`

If you need `hud/model.rs` (W06 owns it), message the coordinator and wait.

## Read first
`docs/game/GAME.md` (crafting and loot), `PITFALLS.md` (the rule that a recipe's ingredients need a drop source),
`memory/sessions/` for #299 and #293.

## Steps
1. Write a test in `recipe.rs`: every recipe's ingredient has a drop source or a crafting source. Fail the test with the list
   of recipes that do not, and fix the data (not the test) for each one.
2. Preview: a recipe with missing ingredients shows the missing count in the gold accent, not the normal text. Check
   `hud_craft` and `hud_grid`.
3. Recipe Book: check the page fits, has one Iron Pickaxe, and lists recipes in a fixed order (#293). Add a test for the order.
4. Crafting output stacks into an existing stack when one exists (the drop merge rule). Test it.

## Tests
- `cargo test --release -p orvale recipe`

## Capture
`hud_craft`, `hud_grid`, `hub_recipes` (if the preset exists; otherwise the Hearthbook recipe page through `+open`).
Before and after for the preview.

## Done when
The drop-source test passes. The preview and the Recipe Book are checked in pictures.

## Not in scope
New recipes. Those need Nate's list of what they should make.
