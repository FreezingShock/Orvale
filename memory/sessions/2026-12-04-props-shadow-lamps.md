# 2026-12-04: plant shadows, lantern light, cheaper vertex shader

Changed (same PR as the atmosphere switch)
- fine.wgsl: each plant takes the sun's shadow map and the lamps buffer, looked up once at the plant's own cell (one shadow tap per fragment, no per-face work; lamps loop breaks at the first empty slot). `PropLayer::new` takes the shadow bind group layout, `draw` takes the shadow bind group. Plants do not cast shadows.
- Vertex shader: the thinning hash and the wind sines are skipped where they do nothing (inside 24 blocks, stiff props, the foot of a plant).

Frame-time note: the PC settled log on main 08eed5f (plants_forest) shows cpu_max about 1 ms, pump_max 0, recv_max 0, but acquire_max 5.6-12.6 ms and p95 5.4 ms vs p50 2.7 ms. So the tail is not CPU work or uploads: the frame waits on the GPU or swapchain every few frames (main pass about 2.25 ms GPU, close to a 2x frame slot at ~300 fps). The plausible plant cost is vertex work (distance, hash, two sines per vertex on every plant vertex); the changes above cut that, but nothing was measured here.
Verified: tests, naga, plants_forest and plants_night render under lavapipe. Not verified: any GPU timing. PC: rerun the settled frame log for plants_forest and compare p99/acquire_max against 5.69/5.58 ms; if still 2x baseline, test with thinning and wind turned off (shader constants) to find which one costs.

## Follow-up (same PR): night/underwater glow fix
Nathan's screenshots showed plants and small props almost daylit at 11 PM and underwater. Cause: #185 (shared atmosphere) had not merged, so main's fine.wgsl still had its own fixed golden-hour light and fog. Merging main into #185 and finishing it fixes the night case. Also added to fine.wgsl: underwater fog and tint (`under_mix`, same as shader.wgsl) and wall-aware lantern light (the occupancy-cube `lamp_visible`, as in the block shader), looked up at the plant's cell. This supersedes the fine.wgsl/draw.rs changes in #200 (the lighting thread should drop those or rebase onto #185).
Verified: terrane_props tests, boundaries guard, plants_night capture under lavapipe: plants are as dark as the terrain. Not verified: underwater and lantern look (no preset; needs the PC), GPU cost.
