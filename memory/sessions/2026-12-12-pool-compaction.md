# 2026-12-12 Pool compaction after the long-play PC run
## Made
Trim on by default, `Pool::maintain` compaction (TERRANE_POOL_COMPACT=0 off), audit page PC section.
## Verified (and how)
Builds; pool unit tests pass; two cloud lavapipe runs (55 compaction steps, no panic, pool size unchanged within noise).
## Not verified
Real GPU: picture identity, pool size at PC scale, hitch cost of the copies. Menu-open hitch cause not found.
## Next
PC rerun with shots before and after; menu-only run to split the 60-100 ms Pack/map opens.
