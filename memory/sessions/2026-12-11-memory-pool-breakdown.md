# 2026-12-11 Memory: what holds the chunk pool

## Made
- `TERRANE_MEM_LOG` gains `pool_leaf_mb`, `pool_lod_mb`; `pool_gpu_mb` includes fringe buffers. Audit addendum in docs/audits/AUDIT_MEMORY_2026-12-09.md.

## Verified (and how)
- Headless run, 4 cores, lavapipe, seed 7, fps_ram: leaves 382 of 480 MB live mesh, lod0 354 MB, pool 568 MB. `cargo test -p terrane_app mem_log` passes.

## Not verified
- Anything on a GPU, PC or Mac. No memory cut was made, so there is no before and after.

## Next
- Decide on indexed quads for leaves (saves ~a third of leaf vertex memory) and fewer level-0 leaf quads; both are mesher, culler and shader work needing a GPU check. Free empty pool pages after a flight (needs a PC run to measure).
