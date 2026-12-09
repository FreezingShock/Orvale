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

## Leaves (added the same day, from Nate's report of hollow trees and LOD leaves cutting through the map)

| # | Glitch | Cause | Status |
| --- | --- | --- | --- |
| 5 | Coarse leaf blocks stand in the middle of near trees. | `lod::rings` keeps a coarse chunk across the whole band under the finer ring (one coarse chunk wide, 64 to 256 blocks). Terrain picks one ring per pixel (`ring_keep`), but `fs_leaf` had no ring test, so both levels drew their leaves there. | Fixed: `leaf_ring_keep` in `shader.wgsl`. Leaves switch whole at the middle of the band, each fragment drawn once. |
| 6 | Big canopies look hollow at coarse levels. | Only level 0 meshes the inner leaf layer (`inner_leaves`), so at level 1 and up a hole in the outer face shows the far side or the sky. Holes were 47% everywhere. | Mitigated: holes halved at level 1 and up; inner layer holes 40% to 30%. |
| 7 | Canopies deeper than two leaf layers are still empty inside at level 0. | The inner list kept leaf faces that look at a leaf with no leaf two cells out, so only the second layer. | Fixed: the test now looks three cells out (`n_up3`), so the second and third layers keep inner faces. No new mesher layer. Bench seed 7, fancy quality: inner 138,699 to 189,453, all quads 1,883,970 to 1,934,724 (+2.7%). |

## Streaming and coarse water (second pass)

| # | Glitch | Cause | Status |
| --- | --- | --- | --- |
| 8 | After a teleport or fast flight, chunks from the old place appear and then vanish. | The world thread meshes a batch prepared before the jump, and `send_batch` sent every chunk in it, wanted or not. The jump's `Msg::Drop` had already gone out, so they arrived as orphans. | Fixed: `send_batch` skips chunks no longer in `wanted`. |
| 9 | See-through slabs standing up from the sea at coarse levels. | A coarse water cell beside a cell that rounded to air kept its side and bottom faces (they are drawn when the neighbour is air). The wall is a rounding artefact, drawn at 50 to 93% alpha. | Fixed: levels 1 and up keep only the water surface (`keep_water_tops`). Not seen in a picture. |
| 10 | Fly-up on the software renderer. | `stream_fly_up` ran with no holes and no replayed reveals, but this box barely moves in flight (3 fps), so it cannot stress streaming. | Needs the PC run. |

## Follow-up: GPU cost of the third canopy layer

PC run of `leaves_forest_edge` before and after #702 (main 3f17fd29 to 36200b37): GPU frame p99 median 2.12 ms to 4.26 ms, CPU p99 flat. The range also holds other merges, and screenshot readback was not split out, so the third layer is a suspect, not proved. Inner leaf faces are alpha-tested layers drawn after the opaque pass with no early depth reject, so each added layer is more shaded fragments. Changes: `TERRANE_INNER_DEPTH=2` switches the third layer off for an A/B run; inner faces now fade out at 50 blocks instead of 70 (`kind == 2` in `fs_leaf`). Decide the default from the A/B.

## Follow-up: coarse canopies hide the ground (Nate, 9 Dec)

Report: "leaves make the ground behind them disappear, the huge tree bush looks weird". Cause found in `gen.rs plant_trees`: a coarse cell took a tree's leaf if any one block landed in it, so at levels 1 to 3 every canopy swelled by up to a cell on each side (2, 4, 8 blocks) into cubes that hid the ground behind. My earlier halving of the holes at coarse levels (#683) made those cubes more solid. Fix: from level 2 up a coarse leaf cell now needs a quarter of its blocks to be leaf (`COARSE_LEAF_SHARE_DIV`), every tree counted so the result stays per cell and load-order independent; holes at coarse levels are x0.7 instead of x0.5. Before and after: `/mnt/project-files/render-audit/coarse_canopy_before_after.png`. Level 1 (2-block cells) keeps every hit, because the far-level test needs a cell over every near leaf; it swells by one block at most. Not seen on a GPU.
