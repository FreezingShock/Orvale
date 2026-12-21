# Pitfalls: items, recipes, drops

Read when you touch `crates/orvale_core/src/gameplay/`, `loot.rs`, `recipe.rs`, or add a recipe or an item. The always-read
rules are in `PITFALLS.md`. How the code works: `docs/kb/game/items-recipes-loot.md`.

- **A recipe is only real if its ingredients drop in play (4 Dec 2026).** The oak axe, cloak and charm needed sap and gem
  dust, and nothing in the world gave either, so the Pack could not craft them without the demo bag. Before adding a
  recipe, check each ingredient has a source in `loot.rs` (or a press), and check it in a real run.

- **Icon sheet before auto-merge.** PR #609 went to a ready PR with auto-merge on before anyone looked at the icons. The heads read as hammers, and the fix took three more commits. Instead: Look at the icon sheet and held captures first, then turn auto-merge on. Pause it while a change is still open.
- **Walk checks depend on frame rate.** move_after_menus walked 90 frames. The PC moved 0.31-0.37 blocks against 0.5 (8 Dec). Headless passed, so only the PC run showed it. Instead: Time walks with wait_ms and set expect moved from that. Check any frame wait that feeds a distance.

- **Escape left the Hearthbook flag set.** Escape hid the Pack and the book but kept book_open. The next M needed a third press, and the script expected the Pack, not the book (8 Dec, found headless). Instead: Close the book in shut_pack. Assert book closed in the script after every close key.

- **A crafting cell that copies a kind loses and duplicates items.** The Pack's grid kept the bag's stack and only named a kind, so a drop looked like it jumped and a craft never used the materials up (8 Dec). Instead: a cell is a real slot, so what goes in leaves the bag; test with a conserving fuzz (`inventory_fuzz`, `drag_state`) and `expect owned` in an input script.

- **Scripted scroll must reach egui.** Act::Scroll only called on_scroll, which returns early while a menu is open, so wheel scrolling in menus could not be scripted or seen in captures. Instead: Use the script's scroll step (now injects egui::Event::MouseWheel via Ui::inject_wheel) and capture after it.

- **Early return skips the new art path.** Leaf blocks returned a solid box before the textured-block path in item_look cube_pieces, so the leaf art never reached icons or the hand (PR #726). Instead: Before adding an art path, read the early returns above it in that function and in its caller, and capture a block of each material.

- **Two recipes with the same ingredients can never both be made.** The grid is shapeless, so the wood sword and the wood shovel (and every pickaxe and hoe) took the same kinds and counts, and the grid always picked one (10 Dec). Instead: give each recipe its own set; `no_two_recipes_take_the_same_ingredients` guards it.
- **An ore block is not a drop.** Iron tools asked for `iron_ore`, but breaking ore gives bars, so nothing could make them, and the source line hid it (10 Dec). Instead: name what `loot.rs` gives (`orvale:iron_bars`), and check the key against `ORES` before using an ore in a recipe.

- **A second way to a piece of gear.** recipe::craft built gear from the item's own recipe and ignored the recipe it was given, so a wood axe from birch took oak logs; the inventory fuzz caught it (10 Dec, #883). Instead: Craft from recipe.ingredients for every Makes; add a test that crafts each alternate recipe from a bag holding only its own ingredients.

- **Stair branch merged a stale main and conflicted again.** Merging an old origin/main into the stair branch conflicted in blocks.rs after #757 had landed, so the merge was redone against the new main. Instead: Fetch origin/main right before a merge and push. If main moved mid-merge, abort and redo the merge, reapplying the branch's table additions to main's copy of the file.

## Block table (moved from PITFALLS.md, 11 Dec 2026, audit phase 5a)

- **The block table is append-only.** Terrain, doors, stairs and the glass pane each landed mid-table or after another
  section's id and forced a renumber or a merge conflict. Append a new section after every section already on `main`, in
  its own const block. Merge `main` right before you open the PR, and check digests for seeds 7, 2026 and 1.
- **Growing the table breaks hard-coded sizes.** The u16 change left the registry, the ids test and two asserts at 256;
  adding eight ids broke a `[&str; 72]` in `crates/orvale_core/src/ids.rs`, seen only in the no-ALSA app build. Grep for the old count
  and "one byte", then build every crate that reads the table (`orvale_core`, and `terrane_app --no-default-features`).
- **Tests that name the last block or count a family break when it grows.** Adding a block after the stairs broke three
  tests; five stair materials broke the sprite count with a bare number. Give a new block a named offset in the test, assert
  the last block by name, and add the per-member count with a comment.
- **A const base lookup must cover every table.** `base_def` searched only `BASE_DEFS` and `WOOD_DEFS`, so a stair on a
  terrain block would panic at build time. Add each new table to every lookup the build reads.
- **The aim name is the drop name.** `profile.block_name` maps every stair state to its drop, so an upside-down stair looked
  like the bottom one. Check with `blocks::def(id).name`; use the drop name only for hardness and drops.

- **Make an item, then walk every list it belongs to.** New items today (cactus, sugarcane, paper, hide, antler) each needed recipe viewer, Collections and Codex entries added by separate follow-up sweeps (13 Dec). Instead: Use the item checklist in the same PR: recipe, Collection, icon, Codex row, then run the icon audit.

- **A model sprite named like its block clashes in the catalogue.** Candle sprites first used their block names (red_candle_3_lit), and catalog::the_catalogue_has_no_clashes_across_kinds failed on 136 prop/block pairs (#1546). Instead: Give a model's sprites their own prefix (wax_, model_) so no sprite shares a block's name.

- **Two PRs both append blocks last of all.** PR 1563 appended WILD_DEFS at the end of blocks::DEFS while 1559 (root crops) and then the cake PR did the same; each landing made 1563 conflict in TOTAL, the build loop, NEW_TAIL and the tail test Instead: Expect the tail of DEFS to move: merge main just before auto-merge, keep the newer table before yours, and count tail asserts from before_<yours> instead of DEFS.len()

- **Recipe reward keys must resolve.** Tier rewards named orvale:golden_carrot, carrot_cake_slice and baked_potato as recipes, but none is a recipe key, so the reward would never unlock. Instead: Test every Reward::Recipe key with recipe::by_key (see farming_crops_use_the_reference_counts_and_every_reward_resolves).

- **A pickable block in the Garden comes back at once.** The Garden respawns a broken layout block instantly, so a block that gives an item when hit (the orchard's fruit) was endless. Instead: Give it its own break rule (leave a spent state) and Respawn::Never in garden_rules::respawn_table.
