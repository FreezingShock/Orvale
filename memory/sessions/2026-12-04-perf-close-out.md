# Performance audit: close-out (launch, menus and play)

Thread: "Speed up launch, menus and play". Start: main 7cad054. End: main after #268.

## Shipped
- #263 far forest checks cheap tests first. Level 4 generation 5.2 to 1.3 ms a chunk, digest identical (seeds 7, 2026, 1).
- #265 docs only: the performance inventory and a superseded drop-outline measurement.
- #268 the launcher's Worker threads setting sets TERRANE_MESH_THREADS when non-zero (it was never read).

## Checked and not changed
- Drop look cache: main's #262 already caches each drop's mesh (`DROP_MESHES`, keyed by item). Nothing to add.
- Dense buffer reuse in chunk generation (32 KB `d` and `over` per chunk): about 2 to 3% of level-0 generation in
  callgrind. Repeated timings on this box ranged 0.25 to 0.39 ms a chunk, so a gain that size cannot be seen here.
  Not shipped. Revisit only with a quieter machine and a count of allocations.
- SipHash in the column and tree maps: about 3% of level-0 generation (callgrind). Not shipped for the same reason.

## Not verified
- Launch time, menu open and close, and frame time. The software renderer under Xvfb is GPU-bound (about 5 fps), so its
  numbers are not used. The Mac thread "Run GPU checks on the Mac" runs parbench and the Worker threads check.
- Not seen running.

## Next
- Level-0 generation is noise-bound (`noise::value` about a third). A faster noise path must stay bit-identical; check
  with the digest before and after.
- Allow cheats is read nowhere. Nathan's decision; the audit thread is gating commands behind it.
