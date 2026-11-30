# Rolling relief and wider tree-free space at spawn only

Status: Decided

The spawn plaza's blend (`blend_outer` 3.5, so out to 140 blocks) pulled the ground flat to the plaza's height,
and trees were cleared to 56 blocks. On seed 7 that made the 40 to 100 block ring flat for 88% of its land.
Now: the spawn landmark adds rolling relief (about 40 blocks across, a few blocks of rise, plus block-scale
micro-relief) that fades in past the plaza edge and out at the far end of the blend. The plaza itself stays flat.
The tree-free radius is 48 (was 56), thinning out to 78. Meadow tree scatter is `0.18 + 0.42 x grove` (was `0.12 + 0.40 x grove`).

**Why:** Nate saw a huge, flat, treeless grass plain near spawn. Most of it was the spawn plaza's flattening, not the
base terrain. Other landmarks keep their own blend, untouched.

**How to apply:** relief is in `terrain.rs` (`spawn_ring_relief`, called only for `Kind::SpawnPlaza`). Keep it zero
inside the plaza so the village stays buildable, and keep the clear radius above the spawn sight line's reach
(canopy reach is 6 blocks). Do not add relief to other landmarks without checking their blends.
