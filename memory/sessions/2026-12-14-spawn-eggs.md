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
