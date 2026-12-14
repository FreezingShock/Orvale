# Maple Spruce warm grass (14 Dec 2026)

## Made
- `MAPLE_SPRUCE_GRASS` warmed about 45% toward red: [70,128,80] -> [124,106,71] (Nate's ask, partway).
- Spruce and giant spruce in Maple Spruce use the fixed `PineLeaf` needle green (`tree.rs leaves`) so they do not follow the warm ground. Nate chose this option on the card.
- Merged the #1193 branch with main as #1355 (conflicts, `Terrain::new` in biomemap, fishing pools, hearth finds 11 -> 13).

## Verified (and how)
- `cargo test --release -p terrane_core -p orvale_core` pass.
- Headless lavapipe captures, seed 7, before/after, wide and aerial (`/mnt/project-files/maple-spruce-tint/ba2_*.png`).

## Not verified
- Other seasons (captures were autumn only), a ground-level shot (camera landed in trees), real GPU, load bench, Mac build.
- Block blend at biome borders (weights in `terrain.rs` ~1970 mix the colour over a soft edge).

## Next
- Maple fern and tall fern (vegetation thread owns the art), forest floor (logs, stumps, mossy boulders), Old Growth Spruce biome, load bench.
