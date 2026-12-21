# World load audit and speed pass (21 Dec 2026)

Cloud box, 4 cores, rustc 1.97.0, main `ce60908`. The world is unchanged: digests for seeds 7, 2026 and 1 are
equal, and so are full meshes (every list the mesher returns) over three camera spots on each of those seeds.

## Where load work goes (callgrind, `TERRANE_BENCH_QUICK=1 bench 7`)

| | Before | After |
|---|---|---|
| Instructions (Ir) | 128.8G | 105.6G (-18%) |

The quick bench is not the same run as the 442G figure in the engine audit, so compare only within this table.

Before: `noise::fbm` 20%, `mesh_padded_core` 15%, `rivernet::sample` 12%, tree growing and its `atan2` about 12%.

## What changed

| Change | Saved (Ir) | Why the output is equal | Toggle |
|---|---|---|---|
| Conifer layers skip cells outside the widest rim; bearings come from a table; grown trees are remembered (a tree reaches several chunks and levels, about 3 grows per tree) | 7.9% | The skip comes before any roll; the table is the same `atan2`; growth is a pure function of `Tree` | `TERRANE_TREE_MEMO=0` (memo only) |
| River pieces are measured in array loops the compiler vectorizes | 1.1% | Same operations in each lane | none |
| All-air chunks (2,366 of 4,576 in view at seed 7) and buried solid chunks return an empty mesh early | 9.1% | Neither has a face to draw; a solid chunk with a lantern still runs | none |

Wall time on this box (noisy, about 30%), one thread, generate and mesh (`bench`, mesh_seams line): seed 7
7.39 to 5.13 s, seed 2026 7.66 to 5.44 s, seed 1 7.96 to 6.23 s. `parbench 7`, 4 threads, three runs:
2.80/2.80/2.92 s to 2.48/2.38/2.00 s.

## Tried and dropped

- A second, tighter distance bound for river pieces (distance to the chord, less the line's bulge). It cost more
  than it saved. It also showed that `rivernet::sample` accepts a channel from a piece it measured only for the
  valley floor, because the side jag can move a piece nearer than its box. Any new cull has to keep that, and
  digests near spawn do not catch it: compare surfaces over a wide area.
- `codegen-units = 1` for `terrane_core`: only 1.4% past the code changes.

## Open (not done)

- `target-cpu=x86-64-v3` (AVX2) measured -13% Ir on the old code. Old processors would crash, so it is the
  owner's call. No effect on the Mac.
- Fat LTO: -7% Ir on the old code, slower rebuilds after each update.
- `noise::fbm` and the height formulas: left alone while the world overhaul rewrites them.
- The app's `build_one` still copies neighbours and floods light for an all-air chunk before the early return.
- No PC or GPU run yet. Upload and streaming order are not measured by these benches.
