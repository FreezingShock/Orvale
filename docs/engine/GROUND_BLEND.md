# Connected ground (ground blend, TERRANE_BLEND)

Status: as of `main` at c7b50cf (10 Dec 2026). Behind an environment switch, off by default. Facts checked by reading the
code. Not seen on a GPU or a Mac. The GPU check is pending.

## What it does

On a block's top face, a neighbour of a higher-ranked ground block spills a ragged fringe over it. So a patch of grass
reads as one surface where it meets sand or dirt, instead of a hard edge. The engine only finds where the fringe goes; the
mesher packs the result per quad, and the shader draws it.

Nate's name for this is "connected textures" (PR #781). It is ground blend, not glass connected textures.

## Where the code is

- **Engine logic:** `crates/terrane_core/src/blend.rs`. `top_fringe` gives the fringe mask for a top face at a padded
  cell, and `face_fringe` does the same for the other faces. Bits 0 to 3 are the side the spilling neighbour is on (+x, -x, +z, -z). Bits 4 to 7 are a
  corner where only the diagonal cell spills (the four diagonals).
- **Ranks:** the game gives one byte per block id, the blend rank. `0` means the block never blends. A neighbour spills
  when its rank is strictly higher. With an all-zero table nothing spills, so the engine's output does not change.
- **Grass-type blocks** carry dirt along their bottom edge, so they never spill down a side face (`blend.rs`).
- **Switch:** `TERRANE_BLEND=1` turns it on (`crates/terrane_app/src/block_art.rs`, around line 20). The shader reads the
  fringe table only when it is on.
- **Mesher:** `crates/terrane_app/src/mesher.rs` packs the mask per quad. Every 64 chunks it prints a log line of chunks
  meshed, solid quads and quads with a fringe.
- **Pages and tint:** `crates/terrane_app/src/pool.rs` (around line 197). Each page word `2k` is the mask and spill word, and
  `2k+1` is the grass tint. Only written when the switch is on.
- **Worker:** `crates/terrane_app/src/worker.rs` (around line 333) is where the game's table is passed in.

## Status and the open question

- The switch is off by default, so the game looks as it did before this work unless you set `TERRANE_BLEND=1`.
- Before it becomes the default, it needs a GPU run. Compare `blend-ground` captures with the switch on and off.
- The memory note says sides and bottoms are included, but `blend.rs` says grass-type blocks never spill down a side.
  Check which one the PC shows before you write it up as done.

## Checks

- `cargo test --release -p terrane_core` covers the blend module.
- Captures: the `blend-ground` set in the project files (spawn and village, before and after) is the reference.
- Load cost: the fringe words add data per page. Measure load and frame time with the switch on and off (`docs/engine/PERFORMANCE.md`).

## Next improvements

- Decide the default with a GPU run, then remove the switch or flip it.
- Confirm the sides and bottoms behaviour against the PC captures.
- Measure the cost of the extra page words on load (the `bench` and `parbench` tools).

## Audit of 13 Dec 2026 (lab `TERRANE_BLEND_LAB=1`, preset `blend_audit`)

Three rows of strips, one edge per neighbouring pair: full ground cubes, slabs and stairs beside cubes, and cover
blocks (moss carpet, petals, leaf litter) on grass. Captured headless on lavapipe (not a real GPU).

- **Fixed:** `snow` (rank 41, tops the list) and `moss_block` (rank 35) had rank 0, so a snow edge and a moss edge stayed
  hard against grass and ground. They now blend like the rest.
- **On purpose, unchanged:** farmland (`tilled_dirt`, `wet_tilled_dirt`) stays rank 0 so a field keeps a crisp edge.
- **Cover blocks** (carpet, petals, leaf litter) sit above the ground and do not change the blend under or beside them.
- **Slabs (round 2, same day):** a slab top blends with a neighbour whose top is level with it: upper-half slabs beside
  cubes, lower-half slabs beside lower-half slabs. A lower slab beside a cube stays hard (the step is the edge). The slab
  takes its base block's rank (`blocks::blend_ranks`, names ending `_slab` / `_slab_top`) and the engine checks the span
  (`blend::face_fringe`, `mesh.rs` slab quads). `TERRANE_SLAB_BLEND=0` turns it off for a capture A/B. Rows D and E of the
  audit lab show it.
- **New biomes:** Cherry Blossom and Maple Spruce ground is not on main yet; only the petals and leaf litter covers are.
  Row C shows those on grass; re-audit when the biome ground lands.

## Wrong-side spill fix (13 Dec 2026, Nate's report)

A block with two different spillers on opposite sides (grass on one side, path on the other) drew the higher-ranked one
on both edges, so the path side wore grass. Cause: one source per axis (`from` for +x/-x, `from_v` for +z/-z).
Now each edge keeps its own neighbour: the 40-bit fringe word is mask (0-7), selector (8-11), source A (12-25) and
source B (26-39), 14-bit ids (`blend::pack_word`). Two distinct sources per face are exact; a third kind borrows B.
The selector bit n says whether slot n (+x, -x, +z, -z) reads B; a corner reads the slot of a side beside it
(`blend::CORNER_SLOT`). The shader reads the selector from bits 28-31 of word 0. Row F of the audit lab (one-block
strips) shows it; capture `wrong_side_before_after.png`.

## Stairs (13 Dec 2026, round 3)

A stair's top tread at the cell top (`ShapeFace` with `at == 16`) now takes a spill from level neighbours: the mesh carries
`Mesh::shaped_fringe` (one word per shaped face, zero for everything else) and the app appends those words after the
quad words, in draw order (finest ring only). The band is drawn per cell edge, so it shows only where the tread's
rectangle reaches that edge. Stairs wear their base block's rank (`blocks::blend_ranks`, names `<base>_stair_<facing>[_top]`)
but never give a spill (`blend::face_fringe` skips prop blocks as spillers): their top is level with a neighbour on only part
of the edge. `TERRANE_STAIR_BLEND=0` turns it off. Row G of the audit lab; capture `stairs_before_after_g_top.png`.
Not done: a stair spilling onto a cube, and side faces of stairs.

## Feathered edge (13 Dec 2026, Nate's dirt-on-stone report)

The band kept its first rows almost solid and sprinkled sparse specks past them, so a spill read as a hard strip with
loose dots in the stone beside it. Now the reach of the spill (`front`, shader `fringe_over`) is smooth value noise
along the edge (about 3 texels per knot, seeded by the block row so neighbouring rows differ), plus up to 1.5 texels of
per-texel grain. The border texel is always the spill's. The edge is grainy but contiguous, 1.6 to 4.6 texels deep, and
no speck sits outside it. Shader only: the fringe word and the mesher are unchanged, so load and mesh cost are the same.
Headless lavapipe capture only (row F, `audit_f_top`); not seen on a GPU. The "dirt on the wrong side of the seam" part of
the report is not reproduced: row F shows each edge wearing its own neighbour.

## Wrong-side dirt in mosaics (13 Dec 2026, Nate's second report)

Cause: the fringe word holds two sources per face, and a face with three or four kinds of spiller (stone, gravel,
cobble, dirt together) made the third kind borrow source B, so that edge drew the wrong block's colour. A stress test
(`blend::tests::dense_mixed_ground_draws_each_edge_from_its_own_neighbour`, 40 random 7-block layers) found 27% of
fringed faces had 3+ kinds. Fix in `face_fringe`: keep the two highest-ranked kinds and leave the other edges hard, so an
edge is either right or plain, never wrong. The test now asserts every drawn edge and corner reads its own neighbour.
Not exact: a third kind gets no fringe. Exact needs a wider per-quad word (4 sources); that costs table memory, so bench
it before doing it. Lab: `blend_audit` now includes `audit_mosaic_top` and `audit_mosaic_close` (20 x 14 hashed mosaic).
