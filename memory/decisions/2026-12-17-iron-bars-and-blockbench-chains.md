# Iron bars grate and Blockbench chains/lanterns (17 Dec 2026)

Status: Decided (Nate, 17 Dec 2026: "iron bars block - horrible", rebuild from his references and Blockbench JSONs; chains
centred when lying; import his chain, lantern and hanging lantern JSONs). Built and captured headless; GPU check pending.

- `iron_bars_block` becomes the grate (Nate's multipart iron bars model) and stays the 9-bar storage recipe. Assumption: the
  block he called horrible is this one (it was a storage cube used as rods in the hall). A separate storage cube can come
  back under another name if he wants both.
- Random part: each cell picks Nate's high/low zig-zag or its mirror, and a side sometimes takes the other height or both
  (hash of the cell). Crossing links stay at rows 7-8 so neighbours always meet.
- Chains and lantern tops follow Nate's JSON box for box; the 45 degree turn is done by the prop layer (`Place::turn`), not
  by stair-stepped voxels. Lying chains cannot turn about their own axis, so their links lie flat/upright in turn.
- Engine: `block::mark_undrawn_shape` (collision from a shape rule, no mesh faces) is generic, for prop-drawn shaped blocks.
