# Dimension memory: measure before trimming (audit item 3, step 1)

## Made
- Every `dim:` line now ends with the heap the program holds and the OS working set (Windows), so a stress run with
  `TERRANE_MEM_LOG=<file>` (2 s breakdown: heap, world chunks, gen caches, pool GPU buffers) shows where the 2.18 GB
  peak (vs 1.55 GB main world) comes from.

## Suspects, by reading (not measured)
- During a conjure both worlds stream at once, each with the full chunk budget, for ~2.5 s.
- The old world's thread saves and frees on its way out; its memory lingers until it finishes.
- `mem_log.rs`: pool GPU buffers "live until the app exits", so the pool keeps its high-water mark across trips.
- `plan_for` keeps the last 4 plans.

## Next
- PC: dimension_stress.input with TERRANE_MEM_LOG; then trim behind a toggle (likely: cap the staged world's budget
  until the swap, and let the pool give back pages), bench before/after.
