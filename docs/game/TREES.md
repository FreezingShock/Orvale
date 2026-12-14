# Trees: species, theme and placement

Trees are generated, not stored. Every tree is a deterministic function of the seed and its own 7x7
cell of ground, so a tree that crosses a chunk edge comes out the same from both chunks.

Code: `crates/terrane_core/src/tree.rs` (species, shapes, `grow`) and `gen.rs` (`plant_trees`,
`far_carpet`). The generic machinery is in the engine crate; which species appear where, and their
colors, is the theme described here. (Worldgen calls the tree code directly, so the species table
lives in `terrane_core` for now. `crates/orvale_core` exists, but the species table has not moved there yet; that is a follow-up.)

## Species

Seven species. Each is a silhouette plus two leaf blocks and a wood block.

| Species | Silhouette | Blocks | Found in |
| --- | --- | --- | --- |
| Spruce | Straight trunk, ragged tiers stepping up to a tip | PineLeaf, wood: Trunk. Snow-capped on top tiers in snow | Pine forest, snow |
| Oak | Trunk forking into 3 to 5 branches, each ending in a leafy clump, with a crown on top | biome leaves, wood: Trunk | Forest |
| Birch | Slim pale trunk with a lean of up to 2 blocks, oval crown | LightLeaf, Leaf, wood: Birch (new block) | Forest, autumn, meadow |
| Maple | Short trunk forking into two limbs, each under its own dome | biome leaves, wood: Trunk | Autumn |
| Acacia | Trunk that bends by one block, flat umbrella canopy | Leaf, LightLeaf, wood: Trunk | Meadow |
| Willow | Dome of leaves with strands hanging down to two to four blocks below the rim | Leaf, LightLeaf strands, wood: Trunk | Lowland forest near water (ground up to 4 blocks above sea level) |
| Palm | Trunk leaning one way, stepping sideways at heights 3 and 5. Eight drooping fronds from the top: straight ones reach three blocks, diagonals two | Palm (new block, #2f8f3a, drawn as cutout leaves), wood: Trunk | Sand on the shore, just above the water; groves where the grove field is high |
| Bush | Round shrub on a stub of one or two blocks, close to the ground | biome leaves, wood: Trunk | Forest edges and thin groves (replaces some oak, birch, maple and acacia) |
| Sapling | Thin stem of two or three blocks with a small leafy tuft | biome leaves, wood: Trunk | Forest edges and thin groves (replaces some oak, birch, maple and acacia) |

Choice by biome (`tree::choose`): pine forest and snow get spruce; autumn 70% maple, 30% birch;
forest 45% willow on lowland ground (up to 4 blocks above sea level), otherwise 72% oak and the rest birch; meadow 60%
acacia, 40% birch. Beach gets palms.

## Palette: ground grass and leaves share one color per biome

Each biome has one grass block. The ground top uses it (`terrain::grass_for`), and broadleaf leaves use
the same block, so a tree reads as part of the ground beside it (Nathan, 30 Nov). Each biome has a lighter
shade; about a third of the leaves use the shade, so each species varies subtly on top of the biome color.

| Biome | Ground and leaf base | Leaf shade | Species |
| --- | --- | --- | --- |
| Forest | ForestGrass 52, 130, 60 | ForestLight 74, 150, 72 | Oak, birch, willow |
| Autumn | Grass block in olive 166, 150, 62 (OliveGrass and OliveLight retired 8 Dec 2026) | same grass block | Maple, birch |
| Meadow | Grass 75, 179, 58 | LightLeaf 111, 191, 74 | Acacia, birch |
| Pine forest | PineGrass 34, 84, 64 | PineLight 52, 112, 84 | Spruce |
| Snow | Snow | PineLight | Spruce, snow-capped on top tiers |

Beach and ocean keep sand. Desert ground is the grass block in straw colour; sand is shore-only. Birch bark is `Birch` 236, 231, 216, close to First light #FDFCC1.
The sunset mood of the Orvale look palette (`BRAND_DIRECTIONS.md`) is carried by the lighting and fog, not these greens.

Open: the forest and autumn greens are the most saturated colors in the world so far; check them at
sunset in the game before settling the exact values.

## Look rules

- Flat palette colors, no textures. Shade is the three face directions (top, +x, +z) in
  the `treesheet` tool. Blue-purple shade, never black, comes with the lighting pass, not here.
- Blocks only. The engine has no fine-voxel (about 1/10 block) layer yet, so trees are built from
  full blocks. The silhouettes use the block grid's steps, clumps and gaps to read as detail.

## Placement

- One candidate tree per 7x7 cell of ground, at a hashed position in the cell.
- Density is a base value plus a slow noise field, set in `terrain.rs` (`column_with`, the `tree_density` block). Two
  fields decide it: `wood` (thick woods) and `grove` (scattered groves in open ground). Base plus range, by biome:
  forest 0.60 + 0.35 wood; autumn 0.20 + 0.65 wood; pine 0.80 + 0.15 wood; marsh 0.30 + 0.30 wood; meadow 0.16 + 0.40
  grove + 0.15 copse + 0.10 rim; highland 0.05 + 0.15 grove; steppe 0.04 + 0.16 grove; snow 0.20; sand on the beach 0.05 + 0.25 grove (palms).
  The old fixed values were replaced by the noise rule (`memory/decisions/2026/2026-11-30-tree-density-noise.md`).
  Trails, steep ground (slope 3 or more) and ocean get none.
- The rim of a wood: forest, autumn and pine density is multiplied by `smoothstep(0.445, 0.50, moist)`, so stands thin
  across the moisture band that draws the forest line. Meadow beside a wood gains up to 0.10 density for lone trees.
  Where density is low (`tree::small_share`), oak, birch, maple and acacia become bushes or saplings more often: 60% at
  density 0.15 or less, none at 0.45 or more. Only the column's own density is read. See
  `memory/decisions/2026/2026-12-04-forest-rim-and-grass-shade.md`.
- Copses: `copse` is a small noise blob (about 15 blocks across, `salt::COPSE`, threshold 0.64 to 0.72) in open meadow. Inside one, trees
  stand close together (clumps and gaps, not an even scatter). Copses are full trees: the bush swap above is for thin
  ground, so copses rarely get bushes. See `memory/decisions/2026/2026-12-04-meadow-copses.md`.
- No trees on steep ground, trails, or within 1.15 radii of a landmark. Beaches take palms only, and only on sand.
- Trees grow up to 6 blocks sideways and 18 blocks up (`MAX_REACH`, `MAX_HEIGHT`). Planting scans
  that margin around each chunk, so a canopy is never cut at a chunk edge.
- Wood overwrites leaves where trees meet; leaves only fill air.

## Far levels

- Levels 0 to 2: the same trees, block for block. A far tree is planted with the exact ground height
  and drawn into the coarse cells it covers, so a level-1 forest has the silhouette of the near one.
  Test: `far_levels_draw_the_near_canopy` checks every near leaf block has a far cell over it.
- Levels 3 and up: too coarse, and too many trees to plant one by one (planting them all cost about
  6 times the generation time). Each forest column is one short stack of its species' main leaf.
  The silhouette is a canopy blob with the right color, not the species shape.

## Cost

Bench, seed 7, full view (`cargo run --release -p terrane_core --bin bench -- 7`), generation only:
merged main 0.45 s for 2,744 chunks; with trees 0.61 s (about 35% more). Meshing was not re-measured
after the tree change.

## Pictures

`cargo run --release -p terrane_core --bin treesheet -- 7 <folder>` writes three PNGs straight from
the generator: `treesheet_species.png` (each species and a snowy spruce), `treesheet_forest_lod0.png`
and `treesheet_forest_lod1.png` (the same forest at full detail and at level 1). This is a flat
offline render, not the game window.

## Not done

- No PC screenshot judged yet. Headless capture mode is on main (Linux, lavapipe), but its pictures are not the PC's
  look. Shots from the game window replace the offline pictures once they are checked on the PC.
- Oak branches are short and mostly hidden by the crown at this block size.
- Far carpets (levels 3+) show no species shape.
- Willows only form in the lowlands near water; there is no water-edge placement pass.
- Palms: the shore sand is narrow, so palms stand at the edge; a wider beach would need a different shore rule.

## Maple Spruce and Cherry Blossom (13 Dec 2026)

Maple Spruce Forest replaces Autumn Woods (Nate, 13 Dec 2026). `Biome::Autumn` stays in the enum for cached data and
saves but is never picked: its old patches and a new belt on the warm edge of the pine forest (temperature 0.37-0.46
with a slow warp, salt `MAPLE_BELT`) are Maple Spruce. Because temperature drops with height, the belt runs along
mountain flanks: forest, then maple spruce, then pine, then snow.

| Species | Shape | Leaves | Where |
|---|---|---|---|
| Maple (tall) | Clear trunk 7-10, three stacked lobes narrowing upward | `maple_leaf` (red all year) | Maple Spruce, ~60% |
| Spruce (tall) | Trunk 13-19 | pine leaves | Maple Spruce, 22% low down to 42% high up (~30%) |
| Giant spruce | 22-29 tall, 2x2 trunk to a third, root flares, drooping tiers | pine leaves | Maple Spruce, 10% |
| Cherry | Crooked trunk 3-5, 2-4 arching limbs, flat leaf pads | `cherry_leaf` (pink all year) | Cherry Blossom |

Cherry Blossom Forest (`cherry_here` in terrain.rs): mild and middling-wet ground (temperature 0.42-0.58, moisture
0.37-0.54), at least 6 above the sea, not steep, inside a patch noise (salt `CHERRY_PATCH`, `CHERRY_PATCH_AT` 0.545).
About 3% of land on seeds 7, 2026 and 1 (2.7-3.2%, `biomemap`). Grass is pale green [138, 194, 104].

The engine draws the red and pink leaves with its spare `AutumnLeaf` and `GoldLeaf` blocks; the game maps them to
its own blocks with `tree::set_leaf_id` (used at every level, so far canopies keep their colour). `MAX_HEIGHT` is 32.
Ground: Cherry gets petal drifts (`cherry_petals`, 1-2 layers), Maple Spruce gets fern, bracken and leaf litter.

`biomemap <seed> <dir> [step] [px] [cx] [cz]` writes a biome map and prints land shares; `biomemap at <seed> x z ...`
prints biome, ground and tree density of points (for camera spots).
