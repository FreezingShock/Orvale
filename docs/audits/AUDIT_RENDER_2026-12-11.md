# Audit phase 2: renderer and GPU cost (11 Dec 2026)

Status: findings pass from reading the code, at main `9015ef8` and later. No GPU timing can be taken on the cloud box
(lavapipe), so every cost here is a reading unless it names a PC run. Read first: `AUDIT_GPU_COST_2026-12-09.md` (pass
order) and `AUDIT_RENDER_2026-12-08.md`. A PC run with per-pass GPU times (`TERRANE_GPU_TIME=1`) on `leaves_forest_edge`
and `creative_menu` was asked for through the coordinator. Its numbers go at the end, and they rank this page.

## Quad budget today (`bench 7`, seed 7, view radius 6, 5 levels; Linux, counted not timed)

| Leaf quality | Quads | Of which leaves (cutout + inner + shell) |
| --- | --- | --- |
| Fast | 1,785,307 | |
| Balanced | 1,982,933 | |
| Fancy (default) | 2,291,320 | 716,103 + 209,158 + 296,855 = 1,222,116 (53%) |

Leaves are still about half of all quads, as on 5 Dec (56%). The inner layer is 9% of quads; its GPU cost is the open A/B.

## Findings, ranked

| # | Finding | Evidence | Tag | Effort | Risk |
| --- | --- | --- | --- | --- | --- |
| 1 | The leaf inner layer (`kind == 2`) cost is still unproven: 2.12 ms to 4.26 ms p99 on 8 Dec spanned several merges. The A/B toggle exists (`TERRANE_INNER_DEPTH=2`). | `shader.wgsl:483`; PRIORITIES item 7 | Measure (PC queued) | S | Look change if dropped |
| 2 | The glass menu blur runs every frame a menu is open, after a full-frame copy, over a world that is also redrawn every frame. That is the likely cause of the creative menu cliff (9 to 17 fps, 9 Dec), not proven. A frozen backdrop (draw the world once when the menu opens, reuse the blurred copy) would remove both. | `render/draw.rs:339`, `terrane_ui/src/glass.rs` header ("cost on the PC is not measured yet"); `app/frame.rs:537` | Fix after PC, behind a toggle | M | Look: the world stops moving behind a menu |
| 3 | The shadow pass, when it redraws, loops over every chunk in the pool on the CPU and issues one draw and one vertex-buffer bind per chunk. It redraws only when the stepped sun moves or the box moves 16 texels, so the cost is spiky, not steady. Grouping by page, or the indirect path the main pass uses, would cut the CPU side. | `render/draw.rs:51` to `81`, `render/shadow.rs:24` | Defer, check the SHADOW lap on the PC | M | Low |
| 4 | Godrays cost 8 to 9 ms on the PC (10 Dec). `TERRANE_GODRAYS=low` and `TERRANE_GODRAYS_HALF=1` exist; the default is `high`, 32 samples. The sky thread owns these files. | `render/setup.rs:509`, project notes | Leave to the sky thread | - | - |
| 5 | Closed, from the 9 Dec GPU audit: a lamp-loop early exit would never fire, because the lantern strength is never 0 (`0.2 + 0.8 * night`, `app/frame.rs:461`), and empty slots already skip at the top of the loop. | `shader.wgsl:143` | Keep (closed) | - | - |
| 6 | Closed, from the 9 Dec GPU audit: the distance discards in `fs_leaf` already come before the texel hash, and the hole test needs that hash. | `shader.wgsl:462` to `500` | Keep (closed) | - | - |
| 7 | Closed: the seed-switch frame copy that runs every frame is enabled only in the check-only `TERRANE_SWITCH=screen` mode. | `render/ring.rs:210` | Keep (closed) | - | - |
| 8 | Pool GPU pages are never freed (see `AUDIT_CHUNKS_2026-12-11.md` #8). | `pool.rs:867` | Keep (known) | M | GPU-only |
| 9 | Water and glass draw by chunk key, not by distance (PRIORITIES item 12). Low risk while water is one sheet. | PRIORITIES | Defer | S | Look |

Cloud check of finding 1 (11 Dec, `tools/verify_cloud.sh --bench --captures TERRANE_INNER_DEPTH=2`): depth 2 drops the
fancy quads from 2,291,320 to 2,245,922 (45,398 fewer, 2.0% of all quads, about 22% of the inner layer). The headless
pictures barely move: under 1% of pixels in `leaves`, `leaves_close`, `forest_edge` and `forest_edge_wide`, 0.12% of
coarse pixels at most, against the 2% fail line. So the third layer costs little to drop in looks; whether it costs
anything on the GPU is still the PC's question (plan section 7 step 3).

## Write pass

Nothing in this phase is written before the PC numbers. Then: 2 (behind `TERRANE_MENU_BACKDROP`, off until a PC bench)
if the creative menu run shows the world and glass passes dominate; 1 is Nate's look call once the A/B is in.
