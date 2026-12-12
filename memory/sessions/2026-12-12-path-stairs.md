# 2026-12-12 path stairs
## Made
Path stair material, `Palette::path_stairs`, `Terrain::path_stair_facing` (terrain.rs); stairs replace about a third of path slab rows where the trail climbs along an axis.
## Verified
orvale_core and terrane_core tests pass; trail_profile adjacency 0 violations on seeds 7, 2026, 1, 42; lod_match unchanged (stairs sit in slab cells). Headless captures (lavapipe) show stair runs on climbing paths: /mnt/project-files/paths-overhaul/stairs_*.png.
## Not verified
Real GPU look (PC). Stair collision on a path climb walked by the player. Stairs on diagonal paths stay slabs.
## Next
Cairns at cut ends; per-biome path material.
