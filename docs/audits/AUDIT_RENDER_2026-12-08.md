# Render and streaming audit, 8 Dec 2026 (first pass)

Pipeline map: `docs/kb/rendering/pipeline.md` and `lod-and-culling.md`. This page records glitches found, with cause and status.
Repro box: 4-core cloud, lavapipe (software Vulkan). It shows logic, not GPU timing.

| # | Glitch | Cause | Status |
| --- | --- | --- | --- |
| 1 | After a teleport or fast flight, a flat cyan sea sheet covers the view while the seabed is missing, then the terrain pops in under it. | Solid chunks go through `Pool` (reveal gate, rise, hidden). Water and glass were uploaded and drawn in `water::Renderer` with no link to the pool, so they showed the moment the mesh arrived. Water-only chunks have no pool entry at all. | Fixed: `Pool::chunk_gate`; water and glass draw with the pool's instance code and rise with the ground. |
| 2 | Water drawn twice (stronger, wrong alpha) during a level swap. | Fine and coarse water both draw until `Msg::Drop`; the dither only covers the ring band. Water is alpha blended, so overlap doubles. | Open. |
| 3 | Teleport and loading lag. | `from_world` channel takes 48 messages a frame, so mesh uploads queue up (coordinator probe: up to 44 s after teleports). | Open: shape uploads by distance and budget. |
| 4 | Water chunks draw in `BTreeMap` order, glass sorted far to near, never merged. | Translucent order is by chunk key. | Open, low risk while water is one sheet. |

Repro for 1: `TERRANE_INPUT` script `/tp 300 60 110` on seed 7 with shots at 0, 0.5, 2, 5 and 15 s. Before: frames 0 to 2 are cyan. After: frames 0 to 2 are sky colour until ground arrives, and the settled frame is identical.
Pictures: `/mnt/project-files/render-audit/gate_before_after.png`.
