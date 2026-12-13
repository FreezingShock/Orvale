# Block art

Status: Decided, 7 Dec 2026 (Nathan: "code-generated per-face pixel patterns", the old "no textures" rule dropped).
Decision: `memory/decisions/2026/2026-12-07-block-art.md`.

Every block face is pixel art on a grid of 16 texels per block edge. Nothing is an image file: the block shader makes
each texel from the world position and the block's entry in the art table. The patterns are fixed in world space, so a
patch of blocks tiles with no seams and never repeats exactly. The palette is in `crates/orvale_core/src/block_art.rs`.

## How it fits together

| Part | File | What it does |
| --- | --- | --- |
| Pattern names and packing | `terrane_core/src/art.rs` | `Pattern` (24 patterns), `Art` (colours, pattern per face group, contrast, glow, seed), `pack()` to four words |
| The game's art and palette | `orvale_core/src/block_art.rs` | `art_for(name)`: one line per block, by name (not id). `table()` for the GPU. The gallery list |
| GPU table | `terrane_app/src/block_art.rs` | Uploads the 4 KiB table once (group 1, binding 2). `TERRANE_BLOCK_ART=0` turns patterns off |
| Vertex | `terrane_app/src/mesh.rs` | Art mode: red is the block id, green 0. Tint mode (green's low bit set): the vertex carries its biome colour |
| Drawing | `terrane_app/src/shader.wgsl` | `surface` picks the face's pattern, `pattern` draws the texel, `pattern_mean` is the far colour |

The vertex stays 16 bytes. Biome-blended grass keeps its per-corner biome colour (tint mode) and draws with the grass
block's art (`TINT_ART`), so grass and leaves still share one colour per biome. Leaves keep their own texel holes
(`fs_leaf`); their art entry is flat.

No block is left as a plain cube. Blocks with a flat art entry each have their own drawing: leaves (`fs_leaf`), water
(`water.wgsl`), glass (`fs_glass` puts a pale rim on each block and two diagonal glints, on the same 16-per-block
grid, fading out with distance), and plants. Plants, rose and wheat included, are cross-shaped walk-through blocks
drawn as fine-voxel sprites (`sprites.rs`, `item_look::plant_sprite`), never as cubes (Nathan, 7 Dec 2026).

## Faces

`Art::same` puts one pattern on every face. `Art::faces(top, side, bottom, ...)` splits them:

- Grass (every grass block): turf on top, a ragged fringe of turf over soil on the sides, soil underneath.
- Logs (oak `trunk`, `birch`, `stripped_trunk`): bark on the sides, rings on the cut ends.
- Chiselled stone: framed panels on top and sides, plain rock underneath. Sandstone: plaster top and bottom, layers on
  the sides.

## Distance

A texel is drawn while it is about a pixel or more on screen. Past that the pattern fades to its mean colour, so far
ground does not shimmer. The mean is the base colour, except the grass side (mostly soil with a little grass), the
underside of grass (soil) and a log end (the ring wood).

## Seasons

Only the grass part of a texel takes the seasons. Soil under a grass fringe stays soil in autumn and winter.

## Glow

`Art::glow` lights the glowing texels of a pattern on top of the light that reaches them: ore clusters (gold, and the
chain ores to come), crystal facets (glow stone) and a lamp's panel. It is not a light source; block light is separate.

## Adding a block

1. Add the block to `blocks::DEFS` as usual.
2. Add a line to `art_for` in `orvale_core/src/block_art.rs`: a pattern and three colours. Stone-family blocks use the
   `STONE` tones so they sit together. Grass and leaf greens come from the biome table, not from here.
3. Add it to `GALLERY` and look at it: `TERRANE_BLOCK_GALLERY=1 TERRANE_CAPTURE=preset:block_gallery+d=36+h=13`.
4. A new pattern: add it at the end of `Pattern` (never reorder), then a `case` in `pattern` in `shader.wgsl`.

## Palette rules

- Warm lights, cool darks: every pattern shades through `lean()`, which pushes lighter texels toward orange and darker
  ones toward blue-purple. Nothing goes black.
- Stone leans a touch lavender, soil a touch plum, wood amber. The stone family's darks have more blue than red or green
  (a test checks it).
- Contrast is per block (`contrast`, 128 as designed). Busy blocks people build with (cobble, brick, planks) are bold;
  ground that covers whole hills (stone, sand, dirt) is calm so a hillside does not turn to noise.

## Icons and held blocks

The bag, hotbar, creative menu and a held or dropped block are not drawn by the block shader. Their model is a grid of
1/16-block plates per face, each painted on the CPU by `terrane_core::art_paint` (a port of the shader's pattern code).
Any cube with patterned art gets this for free. Corner cubes belong to the top and bottom faces, so a side's top and
bottom texel rows (and a z face's outer columns) are drawn by the neighbour. Decision: `memory/decisions/2026/2026-12-07-block-icons-world-art.md`.

## Audit (10 Dec 2026)

What was checked: every block's three colours in `orvale_core/src/block_art.rs`, the contrast and seed overrides, and
the item swatches in `item_forge.rs` (density is one 1/16 unit in both, so they match by design).

- Near-black outlier: `wet_tilled_dirt` (base 74, accent 46 in channel sum). Lifted to a plum-dark soil. The guard
  `no_block_colour_is_near_black` now holds every patterned block to the item floor (channel sum above 90). Flat blocks
  (air, water, glass, plants) are out of scope for it.
- Ten dark triplets (all channels under 70) remain. They are deliberate shade tones: wood bark, ore and soil accents.
- Contrast overrides (104, 88, 110, 100, 80, 70) and seeds are per block on purpose. Seed 5 is shared by three blocks
  with different patterns, which is harmless.
- Not done: a single shared palette between item swatches and block tones, and a visual pass for cross-biome
  consistency. Both need a look from Nate, not a numeric rule.
- Verified: `cargo test --release -p orvale_core block_art` passes (6 tests). Gallery captured under Xvfb/lavapipe
  before and after. Run-to-run noise exists in gallery rows 0, 11 and 12, so use a pixel diff, not byte equality.
  Not verified: GPU look (the PC has not been run for this change).
