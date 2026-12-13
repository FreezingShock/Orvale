# 2026-12-11 near_ocean beach test: exact cache tried, no gain

## Made
- Tried a per-thread direct-mapped cache (8192 slots) for `coarse_height`, used by `near_ocean` and the beach check. Not merged: no gain.

## Verified (how)
- Digests identical with the cache on and off (seeds 7, 2026, 1: 713d3068711b6b1a, 95f1ce610c770752, f85db4b29f84eb34).
- callgrind Ir, `bench 7`, same box: 373.06G before, 373.36G with cache (+0.08%). `base_parts` 98.06G to 97.98G: almost no repeats hit, because coarse levels sample cells wider than 6 blocks apart, so neighbouring columns do not share points. The cache cost (9.0% inclusive) matched what it saved.

## Not verified
- PC timing (PC and Mac unavailable).

## Next
- The beach test is `near_ocean` 7.8% of Ir. An exact (bit-identical) saving is not available this way. The cheap fix is to read an ocean flag from the `wet` grid in `Generator::columns` (AUDIT_WORLDGEN finding 2): it moves the beach edge by up to about a block, so it needs Nate's yes plus before/after beach shots.
- #975 and #993 are still open and both change the world (islands, spawn); they need Nate's look before landing.
