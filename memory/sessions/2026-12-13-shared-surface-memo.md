# Shared surface memo: two thirds of surface() calls were repeats (13 Dec 2026)

## Made
- `Terrain` now holds a shared, sharded memo of `surface()` results (64 mutex shards keyed by point bits, 16K
  points each, cleared when full). `Terrain::new(plan)` replaces the struct literal everywhere (the memo belongs to
  one plan: the plan's bare trail terrain has its own). Toggle `TERRANE_SURFACE_SHARED=off`. The old per-thread
  opt-in memo (`TERRANE_SURFACE_MEMO=1`) is unchanged and still wins when set.

## Verified (and how)
- Scratch count in `shape_with` on `bench 7` (quick): surface() asked 3.73M times for 1.26M unique points; shore
  shapes (258K) and trail ground (15K) are already unique or tiny.
- Digests (`digest 7 2026 1`) identical with the memo on and off: 5dbfa7d0ad82afb4, 47eccbfa5862e9b2, 58d00adaa9c3a4f2.
- Quick callgrind: 126.46G -> 105.31G Ir (-16.7%). Per-thread memo gave 115.5G, ring-from-cache 120.1G. Shard cap
  1<<15 gave 105.02G: not worth the memory. Wall, 3 runs each, 4-core cloud: generate 4.37 s vs 4.79 s mean (-9%).
- cargo test terrane_core + orvale_core pass.

## Not verified
- PC (24 threads): the per-thread memo was 4-7% slower there; this one shares across threads, so it should not
  repeat that, but only a PC load run can tell.

## Limit (the "10x or prove it" ask)
- After the memo, work per unique column is spread: fbm noise ~24% (hash + bilinear, floor already open-coded,
  climate and cell already memoized), rivernet::sample ~19% (candidate loops; an exact floor/cuts split and TILE 16
  gave nothing, 13 Dec), meshing ~10%, trees ~6%, near_ocean ~7%. No single part reaches 10x without fewer column
  evaluations at coarse levels, which changes the look.
- rivernet::acc in the plan build is ~1G Ir per bench (the cost is node heights through drain_height, not acc).
