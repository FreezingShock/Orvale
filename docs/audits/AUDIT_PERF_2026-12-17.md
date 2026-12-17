# Perf audit after the 16-17 Dec merges (main 3f8ca68)

Cloud box, 4 cores, rustc 1.97.0. Run with `tools/verify_cloud.sh --digest --tests --bench --callgrind`.
Instruction counts repeat to about 0.1%; timings on this box swing about 30%.

| Check | 11 Dec (main) | 17 Dec (3f8ca68) |
|---|---|---|
| callgrind bench 7 (Ir) | 372.4G | 431.7G (+15.9%) |
| quads fast / balanced / fancy | n/a here | 2.085M / 2.321M / 2.673M |
| bench build order, all | n/a here | 6.46 s |
| parbench 7, 1 thread total | n/a here | 5.92 s (cold 6.33, warm 1.93) |
| parbench 7, 4 threads total | n/a here | 2.24 s (cold 2.03, warm 0.67) |
| terrane_core tests | | 515 pass, 0 fail, 11 ignored |
| digests 7 / 2026 / 1 7: 713d3068711b6b1a, 2026: 95f1ce610c770752, 1: f85db4b29f84eb34 | 5efcdb8d42c43fbf / 1f354a6312bff21f / 3ac227c2fca38435 |

Digests changed because worlds changed (rivers, climate bands, villages); they are the new pinned values to compare
against, not a regression by themselves.

## Where the +59G Ir sits (inclusive, bench 7)

- `Generator::columns` 206G (47.8%), `Terrain::shape_with` 157G, `Terrain::surface` 138G.
- `landform::river_under` 75.6G (17.5%), of which `rivernet::sample` 66.8G. This is the new cost: the river and
  valley network (watersheds, #1481 climate bands) is sampled per column. `rivernet::sample` already skips segments by
  nearest-first bounds, so the easy wins are taken.
- `mesh_from` 119.8G (27.8%), `mesh_padded_core` 104.5G, `mesh_seams` 73.2G.
- `near_ocean` 27.7G (6.4%, was 6.5% share), `tree_column` 33.0G, `climate_raw` 18.8G, `tree::clump` 12.6G.

## Leads (not done; each needs a digest-equal check)

1. Cache `rivernet::sample` per 4x4 column block for columns far from any segment box (most land): the bbox test
   already rejects them, so the cost is the per-call `Vec` for `cand` and the tile lookup. A reused thread-local
   buffer is output-identical.
2. `Terrain::shape_with` is called about 2x per column near water (shore ring). Share one sample between neighbours.
3. `mesh_seams` re-copies padding for every loaded chunk (see rendering-perf, #541 fixed part of it).

## Not run in this audit

- Stream checks, many-light and many-candle stress, HUD and tooltip cost, memory, GPU timings: need the PC or a GPU
  (lavapipe numbers say nothing about GPU cost). Light labs at night with `TERRANE_BLOCK_LIGHT=0` compare: PC only.
- No code was changed. No optimization landed in this pass: the leads above change hot paths in worldgen and each needs
  digest equality on seeds 7, 2026 and 1 before it goes behind a toggle.
