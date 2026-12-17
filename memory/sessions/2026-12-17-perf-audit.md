# 2026-12-17 perf audit after the night's merges

## Made
- docs/audits/AUDIT_PERF_2026-12-17.md: numbers and hot spots on main 3f8ca68.

## Verified (and how)
- tools/verify_cloud.sh on the 4-core cloud box: 515 terrane_core tests pass, bench 7, parbench 7, callgrind 431.7G Ir.

## Not verified
- Stream checks, light and candle stress, HUD cost, memory, GPU timings, orvale_core test counts (run was cut by a box restart).

## Next
- River sampling lead (audit file, leads 1-2) behind a toggle with digest equality; PC GPU check of the light labs vs TERRANE_BLOCK_LIGHT=0.
- Box restarts between turns: run long jobs inside one turn with sleep polling.
