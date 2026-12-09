# 2026-12-09 Coarse canopies stop swelling

## Made
- `gen.rs`: from level 2 up a coarse leaf cell needs 1/4 of its blocks to be leaf. `shader.wgsl`: coarse hole share x0.7 (was x0.5).

## Verified (and how)
- `cargo test --release -p terrane_core`: 260 passed. Headless `leaves_far` and `far_view` before and after: trees read as separate canopies with ground between them.

## Not verified
- Real GPU. Whether Nate's "ground behind the leaves disappears" is all this (it may also be the near-camera card pass; not reproduced). World digests at coarse levels changed on purpose.

## Next
- Nate or the PC thread looks at a big tree with ground behind it near and at LOD distance, and says if the bush still looks wrong.
