# 2026-11-30: S1 mesh pass split

## Made
- `block.rs`: `is_leaf(b)` (Leaf..=GoldLeaf).
- `mesh.rs`: `Mesh` gains `cutout` (leaf faces) and `glass` (empty until S3). Leaf faces are greedy-merged
  on their own masks, per leaf block type, same `u64` packing. A leaf face is kept against air, water and any
  non-leaf block; leaf-to-leaf is dropped. The merge loop moved into a `greedy` helper. `faces` counts leaf faces too.
- `main.rs` (one line, outside the S1 list): `expand` now also unpacks `mesh.cutout`. Without it every leaf
  would vanish, because leaves left `quads`. S4 replaces this with a real cutout pass.
- Tests: leaf column goes only to `cutout`; leaf beside stone draws its face; leaf-to-leaf hidden, visible
  area equals the old solid total for the same block set, uniform leaves still merge.

## Verified
- `cargo test --release -p terrane_core`: all pass. `cargo build --release -p terrane_app`: builds. `cargo fmt` clean.
- Bench (seed 7, same machine, two runs each). Mesh: before 782/784 chunks/s, after 821/744 chunks/s, so neutral
  within noise. Generation unchanged (1635-1737 vs 1769-1777). Opaque quads 835,627 -> 801,586; the
  difference is now in `cutout`. Bench still counts only `quads`.

## Not verified
- Not seen running (no GPU here). Because `expand` draws cutout with the solid shader, the picture should
  match, with one exception: leaf faces that touch a non-leaf solid (trunk, stone) are now drawn where they
  were hidden before, hidden inside the canopy.
- Non-leaf solid faces against leaves are still dropped. Once S4 punches holes in leaves, trunks inside a canopy
  will show gaps. S4 should decide whether to draw them.

## Next
- S2: make `bench` print `cutout` and `glass` counts. S3/S4/S5 build on the new lists.
