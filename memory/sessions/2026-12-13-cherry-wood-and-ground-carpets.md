# 2026-12-13 Cherry wood, new leaf blocks and ground carpets (new biomes PR 1)

## Made
- Cherry wood set: cherry_log (plum bark, pink rings) and its x/z logs, pink cherry_plank, slabs, fence, stairs, a door
  (Blossom style, five-petal window), log/plank/slab/fence recipes, Hub source text.
- New blocks (NATURE_DEFS, last in the id table): maple_leaf (red), cherry_leaf (pink), moss_block, moss_carpet,
  cherry_petals 1-4 and maple_leaf_litter 1-4 (stages are `_2`..`_4`). Leaf-material game blocks are marked as leaves in
  the engine (`block::mark_leaf_block`, from ground.rs), so they cull and draw like leaves.
- carpets.rs: placing a carpet on one of its kind adds a layer (max four); breaking peels one layer and drops one item.
  Stage blocks are not creative items and read as their family name.
- Sprites petal_drift_1..4, litter_drift_1..4, moss_mat (names differ from the blocks so the catalogue has no clash).
- Wood showcase lab `TERRANE_CARPENTRY_LAB=woods`: maple and cherry rows plus a ground row (carpet stages, moss).

## Verified (and how)
- cargo test --release -p orvale_core and -p terrane_core (boundaries included): all pass.
- Headless lavapipe captures of the woods showcase (seed 7): /mnt/project-files/new-biomes/pr1-woods/.

## Not verified
- No world generation uses the new blocks yet (PR 2). World digest unchanged by design (no gen change).
- Carpet stacking and peeling not hand-played; only unit-tested. No GPU look on PC or Mac.

## Next
- PR 2: Maple Spruce (replaces Autumn Woods) and Cherry Blossom biomes, trees using maple_leaf / cherry_leaf.

## Player notes
- New: cherry wood (planks, slabs, stairs, fence, door), maple and cherry leaves, moss, moss carpet, Cherry Petals and
  Maple Leaf Litter that stack up to four layers.
