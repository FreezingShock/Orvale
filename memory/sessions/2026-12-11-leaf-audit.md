# 2026-12-11: leaf cost audit and lazy cards

Thread "Make leaves 10x faster or prove the limit". Nathan: 10x or the proven limit; every perf change that keeps the
pictures the same, without asking. Sky, loading and menus moved to other threads.

## Made
- `leaf_budget.rs` (ignored test): the real `expand` over the bench view. Cards are 2.99M of 4.84M quads (62%); leaves 81%.
- `TERRANE_LAZY_CARDS=1` (off): cards and inner planes built only within 88 blocks (box distance), remeshed at 88 in and
  112 out. 4.2x fewer card and inner quads, total quads 2.0x fewer, 464 to 230 MB of quads. `docs/audits/AUDIT_LEAVES_2026-12-11.md`.
- Plan step 9, REFERENCE row, audits index row.

## Verified (how)
- terrane_app tests 321 pass; boundary guard passes; fmt clean (cloud, 4 cores).
- Headless captures (leaves, leaves_close, forest_edge, forest_edge_wide): 0 differing pixels with the card thinning
  hash neutralised for the test; with `ADD` at 1e6 bit-identical at default. Byte check of the unchanged vertex prefix in `leaf_budget`.

## Not verified
- Any GPU time, card pop-in in fast flight, remesh load while walking. Default stays off until the PC step 9.
- Digests (no core change; not rerun).

## Next
- PC step 9; if clean, default on. GPU-generated cards (32x to 48x less card memory) need a second pipeline and a PC.
- Found: card thinning hashes the absolute vertex index, so it depends on the pool layout (look change to fix).
