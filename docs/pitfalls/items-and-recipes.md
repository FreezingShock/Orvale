# Pitfalls: items, recipes, drops

Read when you touch `crates/orvale_core/src/gameplay/`, `loot.rs`, `recipe.rs`, or add a recipe or an item. The always-read
rules are in `PITFALLS.md`. How the code works: `docs/kb/game/items-recipes-loot.md`.

- **A recipe is only real if its ingredients drop in play (4 Dec 2026).** The oak axe, cloak and charm needed sap and gem
  dust, and nothing in the world gave either, so the Pack could not craft them without the demo bag. Before adding a
  recipe, check each ingredient has a source in `loot.rs` (or a press), and check it in a real run.
