# 2026-12-18 Custom, varied trees (spruce first)

## Made
- `tree.rs`: one shared `conifer` builder for Spruce and GiantSpruce. Each tree rolls a slender, classic or broad outline,
  a tier spacing, skirt width, an optional one-block lean of the crown, and a different wobble per tier. Every layer from
  the first tier to the spire is filled, the leader is wrapped and capped by a two-leaf spike, so the crown covers the top.
- `roots()` helper: ground-level root arms with a buttress block, used by every full species (not palm, bush, sapling).
- Spruce: dead lower branch stubs with a needle tuft on the bare trunk (giants get 3-6, tall bare trunk to walk under).
- Oak: spreading / classic / upright builds, trunk lean, forking twigs with their own tufts. Birch: twin stems, twigs, tall or round crown.
  Maple: 2-3 limbs, varied domes. Acacia: single umbrella or forked double umbrella (`umbrella()`). Willow: bent trunk. Cherry and tall maple: roots. Palm: wider height range.
- `treesheet` bin: `TREESHEET_VARIANTS=all|<species>` writes `treesheet_variants.png` (8 trees per species).

## Verified (and how)
- `cargo test --release -p terrane_core` (391) and `-p orvale_core` (1396) pass, including reach/height/stability test.
- Variant sheets and a forest patch read by eye: /mnt/project-files/tree-variety/.

## Not verified
- Not seen in the running game or on a real GPU. Leaf counts per tree changed a little; no bench run (load time, quads).
- Old oaks (orvale_core) and village/garden trees were not touched.

## Next
- GPU/PC look check on a pine forest and old growth; bench generate time before/after.
- Maple-spruce maple lobes and cherry pads could get the same per-tier variety.
