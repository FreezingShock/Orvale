# 2026-12-11: load and seed-switch limits

## Made
- `docs/audits/LIMITS_LOAD_2026-12-11.md`: Amdahl bound on load cost, one tried micro-optimisation (reverted), what a real 10x needs.

## Verified (and how)
- Digests equal with the hash change (digest bin). Generation timing before/after on bench 7, 3 runs: no change.

## Not verified
- Nothing on the PC. 24-thread estimate is arithmetic.

## Next
- Nathan: yes or no on coarse-ring cheaper noise (world change) and on near-only-first load order.
