# 2026-12-13 trail landmark gate

## Made
- `landmark_height` helper in `terrain.rs`; gate gap measured after the landmark pull; trail pull moved after the landmark loop and scaled by (1 - landmark weight). Decision note appended.

## Verified (and how)
- Probe of the four PC spots: s7_high_a walkable Path; s7_high_b cut (nearest walkable trail 25 blocks, cliff); s26_high_a and s26_high_b were walkable per profile but gated off, now `on_trail`.
- Captures on software GPU at the PC poses: trail visible at both (`/mnt/project-files/paths-overhaul/landmark-gate/`).
- `terrane_core` and `orvale_core` full suites, causeway test (0 bad), adjacency (0 steps over one block), lod_match pass. `bench 7` level 4: 3.23-3.24 vs 3.19-3.21 before (noise).
- First try (pull before landmarks) failed the causeway test (66 tiles up to 4.7 off at -70,-72 seed 7); second try (pull after, unfaded) broke the village pad flatness tests. The faded version passes both.

## Not verified
- PC GPU look; s7_high_b stays without trail (real cliff cut).

## Next
- PC recheck at the four spots. Cairns at cut ends remain shelved.
