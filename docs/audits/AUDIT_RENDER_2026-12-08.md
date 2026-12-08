# Render and streaming audit, 8 Dec 2026 (first pass)

Pipeline map: `docs/kb/rendering/pipeline.md` and `lod-and-culling.md`. This page records glitches found, with cause and status.
Repro box: 4-core cloud, lavapipe (software Vulkan). It shows logic, not GPU timing.

| # | Glitch | Cause | Status |
| --- | --- | --- | --- |
| 1 | After a teleport or fast flight, a flat cyan sea sheet covers the view while the seabed is missing, then the terrain pops in under it. | Solid chunks go through `Pool` (reveal gate, rise, hidden). Water and glass were uploaded and drawn in `water::Renderer` with no link to the pool, so they showed the moment the mesh arrived. Water-only chunks have no pool entry at all. | Fixed: `Pool::chunk_gate`; water and glass draw with the pool's instance code and rise with the ground. |
| 2 | Water drawn twice during a level swap. | Checked: `ring_keep` in `water.wgsl` already discards a level's fragments outside its own ring box, so overlap is only possible for the frames before `Msg::Rings` arrives (sent at once after a jump). Not reproduced. | No change. |
| 3 | Teleport and loading lag. | `from_world` channel took 48 messages a frame, so mesh uploads queued up (coordinator probe: up to 44 s after teleports). | Fixed: still 48 minimum, then up to 1024 while under 4 ms is spent in the receive loop (`UPLOAD_BUDGET_SECS`). Teleport script on lavapipe: sea fully loaded by the 2 s shot, was not loaded at 5 s. Still to check on the PC. |
| 4 | Water chunks draw in `BTreeMap` order, glass sorted far to near, never merged. | Translucent order is by chunk key. | Open, low risk while water is one sheet. |

Repro for 1: `TERRANE_INPUT` script `/tp 300 60 110` on seed 7 with shots at 0, 0.5, 2, 5 and 15 s. Before: frames 0 to 2 are cyan. After: frames 0 to 2 are sky colour until ground arrives, and the settled frame is identical.
Pictures: `/mnt/project-files/render-audit/gate_before_after.png`.
