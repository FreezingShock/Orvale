# Spawn eggs (14 Dec 2026)

## Made
- One creative-only egg per creature kind (sheep, zombie, skeleton, hare, deer, fox): `creatures/egg.rs` (keys, two colours each), `item_forge::spawn_egg` (code-made voxel egg), materials in `gameplay/data.rs`, rarity Rare, source line in `hub/recipes.rs`.
- New creative tab "Creatures" (glyph E071, existing Wild glyph) holding the eggs; `Category::Creatures`.
- Right-click a block with an egg: `egg_use` in `app/frame.rs` summons on top of that block; level comes from distance to spawn (`Creatures::summon`). Egg is not used up. No recipe.
- Script `docs/workflow/input-scripts/spawn_eggs.input`.
## Verified
- `cargo test -p orvale_core` passes (1098). Headless (lavapipe) script run: tab, icons, and all six creatures spawned.
## Not verified
- GPU look; Mac build (CI checks it). Other creative scripts that count tabs may need coordinates re-checked (tab row is now 9 wide).
## Next
- Creative-only: if survival ever gets eggs, add a recipe. Future creatures: add a `Kind` and the egg follows from `egg.rs`.

## Tab window (same PR, Nate's ask 14 Dec)
- Creative tab row shows 6 slots: All and the last tab (Materials) pinned, the four between slide (`menu/creative.rs::tabs`, `SLOTS`, `MID_SLOTS`). Selecting a tab at a window edge slides one more neighbour in; wheel over the row steps the window; entering/leaving tabs fade and shrink under a clip; small notches mark more tabs; the gold bar rides the slide.
- Scripts: walking forward = click x 569 repeatedly (next tab always lands in slot 4); Materials at x 609. creative_categories, creative_tabs_all, spawn_eggs pass headless.
- Not verified: real mouse wheel, GPU look, Mac.

## Update (21 Dec)
- Merged with main: the eggs now cover chickens and pigs too, the Creatures tab sits last in the new scrolling tab strip (the six-slot window from this branch is dropped).
- `spawn_eggs.input` was written for the old strip and has not been re-run.
