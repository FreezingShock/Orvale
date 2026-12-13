# Valley depth cap: no 100-block walls, no perfect bowls (13 Dec 2026)

## Made
- Cause (audit thread "Find the cause of smooth bowls and sheer walls" plus this session): `sea_cap` forced rivers near
  the sea to sea level on high ground, so beds sat ~100 under the land; `sample`'s floor cone ended at the segment box
  edge as a vertical cliff; the floor was a pure distance cone (bowls).
- `graded_level` caps the sea grade at `cap_at` under the node; `sample` caps each floor at `Seg::cap` under the land,
  fading to zero at `Seg::reach`; `SIDE_NOISE` varies wall steepness. `seal_bank` keeps lifted pond banks off the path.
- WORLDGEN.md section; lod_match seed 2026 limit 2600 -> 2850 with the reason.

## Verified (and how)
- Scratch scan of adjacent columns, 1000x1000: steps >= 6 blocks per land column, seed 7 at 1200,-1200: main 0.514%,
  now 0.065%, valleys off 0.149%; steps >= 20: 2411 -> 0. Seed 7 at 0,0: 0.169% -> 0.050% (off 0.070%). Seed 2026 at
  0,0: 0.387% -> 0.132% (off 0.125%); >= 20: 1859 -> 15.
- Seed 7 x 1416..1456 z -1224: was 189 -> 109 -> 214 (gully floor 100 under the land), now a smooth 3-13 deep valley.
- cargo test terrane_core (no fail fast) and orvale_core pass. LODMATCH land 630 / 2800 / 678.
- Strips r 400 (sea/above): 7 1/3 (main 3/5), 2026 0/4 (0/0), 1 0/0, 5578 2/0. Total 10, same as main.
- Captures before/after: /mnt/project-files/watersheds/walls-cap/.

## Not verified
- GPU look on the PC; mountain LOD seams at seed 2026 on the GPU.
- How coastal falls look where a high-coast stream now meets the sea (expected: steps down the coast).

## Next
- Delta fan and spillway softening WIP: /mnt/project-files/watersheds/part4b-wip.patch.
