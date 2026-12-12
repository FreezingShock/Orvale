# 2026-12-12 Indexed leaves on by default

## Made
- `leaf_index::enabled()` is on unless `TERRANE_LEAF_INDEXED=0`. REFERENCE.md row and audit `docs/audits/AUDIT_LEAF_INDEXED_2026-12-12.md`. Module docs updated (the CPU-path fallback note was stale).

## Verified (and how)
- Cloud box, lavapipe, seed 7: pool_gpu_mb 568 to 417, rss 1706 to 1538 MB (`TERRANE_MEM_LOG`). Off vs on pixel diffs with far-card thinning disabled are at the off-vs-off noise floor. `cargo test --release -p terrane_app`: 353 passed.

## Not verified
- PC frame time, load time, real GPU look; Mac. With the shipped shader a few thousand far-card pixels differ (thinning hash uses pool vertex index).

## Next
- PC bench via the PC thread (p50/p99 and cold load, off vs on).
