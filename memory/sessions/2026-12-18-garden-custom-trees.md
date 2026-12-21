# 2026-12-18 Garden trees custom and varied

## Made
- `garden_layout/trees.rs`: oak, birch, pine and fruit trees now build per tree from their own rolls (`tp`), like the world trees in PR #1681.
  Roots (`root_cell`), oak limbs to two off-centre crown lobes, birch twigs and twin stems, fruit-tree limbs and lobe,
  pine tiers (slender/classic/broad, drooping skirts, per-tier and per-side wobble, solid capped spire, dead lower stubs).
  Old oaks were already custom and are untouched. No trig or powf: results are the same on every machine.

## Verified (and how)
- `cargo test --release -p orvale_core garden` (74 pass). Garden shots with `DIM=garden tools/snap.sh` (software renderer): /mnt/project-files/tree-variety/garden/.

## Not verified
- Real GPU look; no bench of Garden chunk generation time.

## Next
- Ground-level Garden shots for roots and pine stubs; look at tree counts per zone if it feels thin.
