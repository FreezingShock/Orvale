# 2026-12-21 Flower pots
## Made
- `orvale_core/src/flower_pots.rs`: 5 pot shapes (small, medium, big, tall, dark glaze) as fine-voxel sprites from Nate's Blockbench boxes, an empty `flower_pot` item (2 clay make 2) and 34 `potted_*` blocks (14 flowers, mushroom, 4 tall flowers, ferns/shrubs/grass/cactus, 9 sapling sprouts). Plan and how to add a plant: `docs/game/FLOWER_POTS.md`.
- The plant in a pot is the plant's own existing prop, shrunk and lifted (`Place { scale, dy }`) as a second prop of the same cell (`ground::placed_more`): no new plant geometry, plants keep their own sway. `fine.wgsl` divides a shrunk prop's sway by its scale so the lean is not rounded to nothing.
- Right-click a plant on an empty pot plants it (`worker::place_block_in`); a break lifts the plant out and leaves the pot (`flower_pots::peel` in the break path). Pot collides with its box; aim box covers the plant. Look-at name stays "Flower Pot" (one name per family).
- Lab `TERRANE_POT_LAB`, preset `pot_lab`, script `docs/workflow/input-scripts/pot_plant.input`. Catalogue SHARED entry for the older village `flower_pot` prop.
## Verified
- `cargo test -p orvale_core --lib` and `-p terrane_props` (see PR for results), boundary guard, fmt on touched crates, clippy terrane_core.
- Headless captures (software Vulkan): pots and plants look right; two frames at different wind clocks show only the plants move (/mnt/project-files/flower-pots/sway_two_moments.png).
- Scripted run: planting uses the plant and fills the pot, a break empties it, a second plant goes in.
## Not verified
- Never seen on a real GPU (the shader change is untested there). The lifted plant's pickup was not checked (headless pickup unreliable). Sway amount is a look judgement from still frames.
- Nate's nether-only plants (azalea, bamboo, mangrove, crimson/warped, eyeblossom, torchflower, wither rose) have no plant in Orvale, so no block.
## Next
- PC/Mac look at the scales (`PLANTS`), the saplings and the sunflower; maybe let villages use the new pot.

## Follow-up (same day)
- Removed the unused old `flower_pot` prop sprite and its catalog entry (never placed anywhere).
- Perf audit: 1660 voxels in six sprites, built in 0.3 ms; per pot two instances. GPU A/B not run (no GPU here).
- Not verified: the lifted plant landing in the bag (headless run showed no drop count; same code path as carpet peel).
