# 2026-12-13 Pool idle trim and compaction retune
## Made
Trim every frame (was only on insert), compaction under 75% used with 96 chunks per 0.25 s while 20%+ is free; audit notes.
## Verified (and how)
Builds, pool tests pass; cloud lavapipe run: pool fell 417 to 230 MB at idle (before: stayed).
## Not verified
PC: peak pages and gpu_reserved_mb in a long flight; picture identity; cost of the extra copies.
## Next
PC long-play run, compare pool_pages and gpu_reserved_mb to run 4 (65 pages, 3.3 GB reserved); if still high, try smaller pages with a bench.
