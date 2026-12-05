# Rolling relief past the spawn pad, on current main

Status: Decided

The spawn landmark now adds rolling relief past its flat pad (rim distance 56 blocks, the blend's flat edge).
It is zero on the pad and across the village (its farms reach about 50 blocks out), fades in over 18 blocks,
and fades out over the last 24 blocks of the blend (at about 116 to 140 blocks). It uses two new salts,
`SPAWN_RING_HILLS` (0x5B6) and `SPAWN_RING_MICRO` (0x5B7).

**Why:** on current main the 56 to 100 block ring around spawn is still flat (seed 7: 93% of land flat, height
sd 0.72). The copses and village work on main did not change the ground.

**How to apply:** the relief lives in `terrain.rs` (`spawn_ring_relief`), called only for `Kind::SpawnPlaza`.
Keep it zero over the pad and the village. Digests change near spawn for every seed; that is expected for a
terrain change and must be called out in any PR that changes it.
