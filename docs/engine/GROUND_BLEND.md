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
