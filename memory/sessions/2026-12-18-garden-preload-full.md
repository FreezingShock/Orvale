# 2026-12-18 garden preload full

## Made
- Found why the Garden was not fully loaded at the walk-in: the staged world's messages sat unread during the conjure, so after 256 (`MESH_BACKLOG`) the worker's back-pressure stopped it. Only ~256 chunks were ready; the rest generated after entry.
- travel.rs: each frame the app moves the staged world's finished chunks into the trip's hold (CPU only), so the world keeps generating and meshing at full speed during the conjure. On the walk-in the held chunks replay into the pool first, with a 12 ms upload budget a frame (`DIM_REPLAY_SECS`) while the gateway wash covers the frame. New log lines: `dim: swap ... N held` and `dim: full, held chunks uploaded X ms after the walk-in`.
- Toggle: `TERRANE_DIM_PREDRAIN=0` restores the old behaviour, for before/after benches.

## Verified (and how)
- terrane_app builds; boundary guard passes.

## Not verified
- Not run. Needs the PC bench: thinway_garden / dimension_stress with TERRANE_DIM_PREDRAIN=0 vs default, compare held count, `dim: full` time, chunks at the walk-in, and frame time on the replay frames.

## Next
- If upload frames hitch past the wash, lower DIM_REPLAY_SECS or upload to a second pool during the conjure.
