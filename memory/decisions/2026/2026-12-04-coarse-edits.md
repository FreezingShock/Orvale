# Decision: saved edits show at coarse levels on their corner voxels

Status: Decided (4 Dec 2026, thread "Fix silent save failures and coarse-level edits"). Supersedes the "Edits apply at level of detail 0 only" line in `2026-12-03-edit-deltas.md`.

## Decisions
- A coarse chunk (level `L` of 1 and up) covers `2^L` finest chunks along each axis. Its coarse cell `c` stands for the finest block at `origin + c * 2^L`, the corner the generator samples for that cell. An edit shows at level `L` only when its block sits on that corner grid. Off-corner edits stay at level 0. Code: `world.rs` (`coarse_overlay`, `finest_box`, `live_edits_in`, `apply_coarse_edits`).
- Saved edits for those finest chunks come from `RegionStore::load_edits_in` (`region.rs`), which reads each region the box touches once. An edit in memory wins over the saved copy of the same chunk.
- A coarse chunk is cut from its unedited generated copy, as a level-0 chunk is. The generated-chunk cache never sees an edit.
- Not done: a coarse chunk already on screen is not re-cut when an edit lands in it. It picks the edit up when it next loads.

## Why
- Walking out of the finest ring used to show the dug hole reverted. Corner edits are the cheapest rule that is the same for every level, and it does not need the finest terrain to decide.
- It is deterministic: each voxel of a coarse chunk maps to at most one edit, so the order of loading does not matter.

## Measured (4 Dec, Linux container, `bench -- 7`)
- No edits in the bench's world: level sums for origin/main and this branch overlap (3.2 to 4.1 s base, 3.4 to 3.8 s branch, run to run). No measurable change.
- 512 coarse chunks with a saved edit set: 0.59 to 0.63 s with the save, 0.58 to 0.61 s without. The region reads are not visible at this size.
