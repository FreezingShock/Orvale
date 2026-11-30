# Ground foliage: grass, ferns and flowers

Foliage is generated, not stored. A plant is a deterministic function of the seed and one world column,
so it comes out the same from any chunk, in any load order (the same rule as trees).

Code: `crates/terrane_core/src/foliage.rs` (sprites, placement) and `tests/foliage.rs`. Offline pictures:
`cargo run --release -p terrane_core --bin foliagesheet -- 7 <out_dir>` writes `sprites.png`, `meadow.png`
and `counts.txt`. Like trees, the species table lives in `terrane_core` for now; moving the theme to
`crates/orvale` is a follow-up once that crate exists.

## Plants

Each sprite is a 10 x 10 x 10 grid of voxels: one tenth of a block on each side (the fine-voxel scale in
`CLAUDE.md`). A sprite sits on the top face of one ground block. Every variant is a fixed shape, drawn
from its own seeded recipe; the world only chooses which variant grows where.

| Plant | Shape | Variants | Grows in |
| --- | --- | --- | --- |
| Tall grass | 5 to 8 single-voxel blades, 5 to 9 voxels tall, bending outward toward the tip | 3 | Meadow (45%), forest (40%) |
| Short grass | 3 to 5 blades, 2 to 5 voxels tall | 3 | Meadow (55%), forest (35%), autumn, pine forest |
| Fern | Stem of 3 or 4 voxels, 5 or 7 fronds arching out and down, side leaflets | 2 | Forest (25%), autumn (30%), pine forest (60%) |
| Daisy | Green stem, 3x3 ring of petals around a gold centre | 3: white, pale yellow, pale pink | Meadow flower patches (60% of flowers) |
| Poppy | Taller stem, cup of four petals, dark centre, one cap voxel | 3: red, orange, crimson | Meadow flower patches (40% of flowers) |

Grass colour is the colour of the biome's grass block (`terrain::grass_for`, via `foliage::tint`), so the
plants read as the ground they stand on. Blades get lighter toward the tip. Ferns are a shade darker.
Flowers use their own petal colours. No textures.

## Placement

For each ground column (`spot` in `foliage.rs`):

1. The column must be above water (height above `SEA + 1`) and its top block must be its biome's grass.
   Sand, stone, snow, paths and water get nothing. Beach, ocean, desert and snow are excluded by biome.
2. No plants within 1.15 landmark radii, as for trees. This keeps the spawn plaza clear.
3. Patches: a fractal noise field (`fbm`, 3 octaves, 0.045 per block) is smoothed into 0 to 1. A cell gets a
   plant only if a hash is below the biome's base chance (meadow 0.85, forest 0.55, autumn 0.45, pine 0.35)
   times the patch value. Plants gather in clusters, with open ground between.
4. Flower patches: a second, larger-scale noise field (0.09 per block) gates the flowers, meadow only.
   Flowers are about one plant in eight in the test window, and they sit inside the flower patches.
5. The plant kind is picked by hash within the biome's table, and the variant by hash modulo the variant count.

Tests (`tests/foliage.rs`) check: sprites fit the box and are stable, variants differ, grass is taller than
short grass and flowers have a head, the tint equals the ground block colour, plants only grow where their
biome allows, every variant is picked somewhere, plants cluster (a neighbour is well above the base rate),
and placement does not depend on the order cells are visited.

## Look rules

- Flat palette colours, no textures. Shade is by height and a small per-blade jitter.
- Dark tones are never black: the darkest shade used is about 0.7 of the grass colour.

## Not done yet

- Not drawn in the game. The engine has no fine-voxel layer yet (`docs/engine/` and `memory/DECISIONS.md`):
  the mesher produces block quads only. The next step is a per-chunk fine-voxel mesh drawn with the
  existing pipeline. That touches `terrane_app/src/main.rs`, so it waits for the main.rs module split.
- No hook in `gen.rs` yet. It belongs in `build()` at level 0, after `plant_trees`, for each column whose
  air cell above the top block is empty, once the fine layer exists. Trunks must win over a plant at the
  base of a tree.
- No sway. A vertex-shader wobble is cheap to add later; it needs the renderer.
- No culling by distance. Plants only at level 0 (`far_carpet` is for trees). The draw step will need a
  distance cut-off.
- Breaking a grass block should remove the plant on it. Editing is block scale, so the plant goes with
  its block.
- The look is not checked against the Orvale look palette at sunset. Check it in the game first.
