# Stale cull bind groups after page trim (18 Dec 2026)

## Made
- `Pool::page_epoch` bumps whenever a page gets fresh buffers (`trim` retiring a page, a retired page coming back in `place`).
- `Culler::cull` remakes its per-page bind groups when the epoch changed. Before, the groups kept pointing at the old
  records/args/order buffers, so a replaced page was culled into buffers nobody drew from: its chunks never showed.
- Pool diagnostics (`TERRANE_POOL_DUMP=1`): uncovered coarse chunks, page overlap/alignment check, stretched vertices (4 cells).

## Why this is the cause (reasoned, matching the PC run of 18 Dec)
- Wedges: gone with `TERRANE_AB_NO_INDIRECT=1` (CPU draw path, no culler) and when world 1 loads straight (no empty
  select period); present after title -> select -> game, also with no gen cache and no preload.
- During the select the view is tiny, extra pages sit empty for `TRIM_AFTER` and are replaced. The finer chunks that later
  land in such a page are masked as present by the pool but never drawn, so coarse LOD slabs show and never refine.

## Verified
- Release build compiles (Linux). No test can create a GPU page here.

## Not verified
- Not seen fixed on a GPU. Needs the PC run: lod_real_world.input default variant, wedges gone, same flow as before.
- Not checked that a trim happens in the select window (log line for it would help).

## Next
- PC confirm via coordinator; stair bug at seed 9347 still unreproduced.
