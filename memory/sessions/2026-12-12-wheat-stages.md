# Wheat stages and seed pouch (12 Dec 2026)

## Made
- Seed item: a tied burlap pouch with glowing gold grain in its mouth (`item_forge::seed_pouch`). Item id `orvale:wheat_seeds` unchanged.
- Stages 0 to 6 each have their own silhouette (sprout, one leaf, paired leaves, swelling, green head, yellow-green head, pale gold head with pollen). Ripe wheat: dense with a second rank, long gold ears with flank grain, leaning heads.
- Farm lab gets two close views `farm_lab_stages_a` and `_b`. Icon sheet test includes the seed.

## Verified (and how)
- `cargo test -p orvale_core`: 895 pass. Release build on Linux. Lavapipe captures of the lab (not a real GPU).
- Voxel counts per sprite, before to after: ripe 152 to 309, stages 15/35/62/117/133/144/144 to 13/47/94/176/179/200/211.

## Not verified
- No GPU meshing or frame bench for a full field; ripe wheat has about 2x the voxels, so a big ripe field costs more. Needs a PC bench, and a trim if it shows.
- Mac and Windows builds (CI).

## Next
- PC bench of a large ripe field; trim ripe voxels if it costs.
