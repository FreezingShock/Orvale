# Session: block art performance audit (7 Dec 2026)

## Made
- `docs/audits/AUDIT_BLOCK_ART_2026-12-07.md`: the audit. Art on vs off has no CPU cost by construction. The GPU
  cost is ranked from code and not measured. Recommends a Mac GPU run before any shader change.
- No code change. A memoised `art()` table was measured (about 4 ns per call) and not landed: no measurable gain.

## Verified (and how)
- Branch base checked: `origin/main` 8c582b7 (#516).
- `art()` lookup timed with a temporary release test (400k calls, 1.7 ms). Test file removed afterwards; the tests
  folder was restored from git after an accidental delete.
- Read the toggle (`terrane_app/src/block_art.rs`) and the mesher path: the toggle only flips one bit.

## Not verified
- GPU cost, frame time, memory: the cloud box has no GPU and no Vulkan ICD.
- The look with `TERRANE_BLOCK_LIGHT=1` (off by default).

## Next
- Mac GPU run (Nathan): art on vs off at `village_windows` and `stand_plaza`, frame log settled, 3 runs each.
- Then decide on a `cells()` optimisation, with an exact texel match test.
