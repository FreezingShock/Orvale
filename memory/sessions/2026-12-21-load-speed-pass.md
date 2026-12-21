# World load speed pass (21 Dec 2026)

## Made
- Trees: conifer rim skip and bearing table, grown-tree memo (`TERRANE_TREE_MEMO`). Rivers: `seg_distance` in
  vectorizable loops. Meshing: all-air and buried solid chunks return early. Audit:
  `docs/audits/AUDIT_LOAD_2026-12-21.md`.

## Verified (and how)
- Digests seeds 7, 2026, 1 equal before and after. Full meshes hashed over 9 views (3 seeds x 3 spots): equal.
- Callgrind `bench 7` quick: 128.8G to 105.6G instructions.
- `cargo test --release`: terrane_core, orvale_core, terrane_app pass.

## Not verified
- No PC or Mac timing, nothing seen on a GPU.

## Next
- PC: `bench 7` and `parbench 7 1,8,24` at `ce60908` and at this change.
- Owner's call: AVX2 build (`target-cpu=x86-64-v3`, -13% Ir, drops old processors).
