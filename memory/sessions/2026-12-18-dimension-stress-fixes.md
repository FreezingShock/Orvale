# 2026-12-18 dimension stress fixes

## Made
- dimension_stress.input void edge: health check accepts creative max above 100; waits for settled chunks instead of wait_near after the void rescue.

## Verified (and how)
- Script parse only (no local run). Stress3 on the PC (main 70c24572): 87 PASS, the 2 FAILs were these two checks.

## Not verified
- Rerun of the stress script on the PC after this change.

## Next (memory, audit item 3)
- Stress3 mem log: Garden chunks ~6 MB, pool used ~31 MB, plans 6 MB (measured locally), yet heap grew ~330 MB during idle conjure + double conjure while still in the main world. Pool GPU buffers (568 MB) never shrink. Suspect staged/cancelled trip worlds or retired world threads. Next: heap-profile PC run (mem_log feature "heap-profile") before any trim.
