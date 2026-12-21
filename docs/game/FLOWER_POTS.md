# Flower pots

Built 21 Dec 2026 from Nate's Blockbench pot models (`flowerpotmodels/` in the project files: small, medium, big, tall and
nether pots plus the empty pot, credit BlueHDGaming). Code: `crates/orvale_core/src/flower_pots.rs`.

## How it works

- One item, `flower_pot` (2 clay make 2). It stands on a floor like a candle and collides with its own box.
- Right-click a plant on an empty pot: the pot becomes `potted_<plant>`. Each plant has its own pot shape (`PLANTS`):
  small for the short flowers, tall for sunflower, lavender, foxglove and heather, medium for ferns, shrubs, grass and the
  cactus, big for the nine sapling sprouts, a dark plum glaze for the mushroom.
- Left-click (break) a potted plant: the plant drops and the empty pot stays. Break the empty pot to get the pot.
- The pot is 5 small fine-voxel sprites (`pot_*`, 150 to 540 voxels, one drawn from the boxes in each Blockbench file).
  The plant is NOT in the pot's model: `flower_pots::plant_prop` returns the plant's own existing prop (wild flower, fern,
  sapling sprout, cactus) as a second prop of the same cell, scaled about the cell middle and lifted to the soil
  (`Place { scale, dy }`). No new plant geometry, nothing added to the prop library, and the plant keeps its own wind
  sway. `fine.wgsl` `place_prop` divides the sway of a shrunk prop by its scale so the lean is not rounded away.
- Half-voxel neck of the Blockbench pots does not fit the 16 grid: it is a darker band layer instead.

The wild flowers themselves are drawn in `flower_models.rs` (crossed pixel-art cards, three models a species), so a potted flower
shows the model its cell picks.

## Adding a plant

Add a line to `PLANTS` (potted block name, plant block name, pot style, scale) and the potted block follows. The plant block
must have a prop (`item_look::plant_sprite`), be a sapling sprout, or be the cactus. Bump nothing else: `COUNT` follows.

## Not done

- Nether-only plants of the pack (crimson, warped, eyeblossom, torchflower, wither rose, azalea, mangrove, bamboo) have no
  plant in Orvale yet. Pot shapes for them are in his files (`nether_flower_pot`, `big_flower_pot_azalea`).
- No pot dye or wall pot. Villages do not use the new pot (their `flower_pot` prop is the older loose one).

## Performance audit (21 Dec 2026)
- Cost per placed pot is two prop instances (pot + plant), the same as any model block; no per-pot meshing.
- The six pot sprites total 1660 voxels (184-536 each) and build in about 0.3 ms (`cargo test -p orvale_core --release flower_pots::tests::cost -- --ignored --nocapture`, 4-core cloud box). Plant sprites are shared with the loose plants.
- The shader change (`fine.wgsl`, sway divided by scale) is one branch taken only for shrunk props. Not measured on a GPU: needs the PC A/B (many pots in view, wind on and off).

## Lifting a plant (22 Dec fix)
- A held left button used to carry on into mining the empty pot. Now the press ends when a potted plant is lifted (`update_mining` in `app/frame.rs`); the next press breaks the pot.
- The lifted plant is picked up like any flower: it goes to the Flower sack first, not the bag, so `expect count poppy` does not see it. Scripts use `expect have_min <item> <n>` (bag and sacks).
