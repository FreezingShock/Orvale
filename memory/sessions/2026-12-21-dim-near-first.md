# 2026-12-21 load the Garden nearby parts first

## Made
- Nate picked "Load only nearby parts" (21 Dec) over a full load before arrival.
- Trip hold cap 2560 -> 1280 (`TERRANE_DIM_HOLD_MAX`).
- Staged trip worlds now build nearest first (`Cmd::NearFirst`), both ways. Lowering the cap alone was wrong: the
  staged world built coarse first, so 2560 held only 32 finest chunks and 1280 would have left the middle ring unheld.
  `TERRANE_DIM_ORDER=coarse` restores the old order.
- `dim: swap` now logs held MB and held chunks per detail level.

## Verified (and how)
- Linux box, lavapipe, seed 7, 4 cores, scripted walk-in (stand in the gateway), ~80 s preload (much longer than a real conjure):
  - old (2560, coarse): 17 MB of chunk data held; L0 32, L1 97, L2 1144, L3 752, L4 360.
  - new (1280, near): 65 MB held; L0 409, L1 24.
  - Arrival screenshot two frames after the swap shows no holes in view; same as the old one.
- Heap at the swap was 415-488 MB across runs with no clear trend; not usable.

## Not verified
- No PC run. The 85 KB a message behind "saves about 100 MB" does not match the chunk data measured here (about 7 KB
  old, 52 KB new per message), so the saving is unproven. Held CPU data went up, not down.
- How much is generated during a real ~2.5 s conjure, the far side filling in, and replay frame time (nearby chunks
  are heavier to upload).

## Next
- PC: dimension_stress twice with TERRANE_MEM_LOG: default, and `TERRANE_DIM_HOLD_MAX=2560 TERRANE_DIM_ORDER=coarse`.
  Compare peak working set, `dim: swap` / `dim: full` lines and replay frame times.
- thinway_garden.input misses the portal on a slow renderer (falls before conjuring, and walking steps over the gate).
