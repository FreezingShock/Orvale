# 7 Dec 2026: cold generation speed pass

## Made
- `gen.rs` `columns`: the shore rules (sand, bank trees, marsh clay) read a grid of known wet columns round the
  footprint (`SHORE_REACH` = 7 blocks, on the level's own grid) through `Terrain::column_near`, instead of computing
  those heights again through the shore memo. That search was 44% of cold generation after the rivers PR.
- Level 1: the four exact fine samples only on footprint edge cells (the only ones that meet level 0) and near the
  water line; elsewhere the 3 x 3 window of centre samples gives height, low and water.
- `terrain.rs`: envelope grid heights memoized on their own (each serves nine envelope nodes); the last envelope
  square is kept per thread.
- `landform.rs`: the middle-line search shares its two warped step points between the river classes.
- `tests/lod_match.rs` counts edge cells only (centre sample 849/2589/720, mean rule 711/1935/616: the limits).

## Verified (and how)
- Instruction counts (callgrind, generation of the 3056-chunk view of seed 7, one thread, this 4-core cloud box):
  before the overhaul (38c0dad) 23.1G; main before the rivers (27ad41e) 44.0G; rivers PR 52.9G; this branch 32.5G.
  So 1.41x the pre-overhaul cost, with rivers above the sea included; 0.74x of the main of this morning.
- Wall clock, same box, five alternating runs: pre-overhaul 1.97-2.67 s, 27ad41e 4.03-5.41 s, this branch 3.20-3.89 s.
- `cargo test --release -p terrane_core`, `-p orvale_core`: pass.
- Output changes slightly (sand and bank trees near trails, level-1 interior tops); no other change intended.

## Not verified
- No PC numbers. Load timing on the PC (22 threads) not run.

## Next
- Tree candidates (`tree_column`) still search for water the slow way: about 9% of cold generation.
- The level-0 ring of shore samples is about 9% of height calls; a world-aligned shared grid would remove it.
