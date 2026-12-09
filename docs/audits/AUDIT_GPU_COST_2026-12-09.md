# GPU cost per frame audit (9 Dec 2026)

Lane: GPU time. Goal: find the passes that cost the most GPU time and cut them without changing the Orvale look.
Scope: reading `render/draw.rs`, `render/shadow.rs`, `shader.wgsl`, and the 8 Dec render audit. No GPU timing was taken in
this audit. The cloud box runs lavapipe (software Vulkan), so its numbers say nothing about the RTX 3060 Ti. Every cost
below is a reading of the code, not a measurement, unless a line says otherwise.

## Pass order (`render/draw.rs`)

1. `shadow`: sun depth pass into a 4096 x 4096 map. Skipped when `shadow_key` is unchanged (the box moves in 16-texel steps).
2. Culling: GPU culler writes one indirect draw per chunk slot, or the CPU frustum path.
3. `main`: opaque chunks, then leaves, then ground plants, then seabed props, then the sky (last, depth-tested).
4. `main 2` and water: translucent surface, glass, light shafts (only with the eye under water).
5. Figures, particles, snow, then the hand, screen and preview passes.
6. Glass menus (a blur of the finished frame) and the pause menu.

## Findings, ranked by likely GPU cost

### 1. Leaf overdraw (highest suspicion, not measured)

- Leaves are alpha-tested with `discard` in `fs_leaf` (`shader.wgsl`, around line 305). A discarded fragment still costs
  its shading work up to the discard, and the pass has no early depth reject for the discarded holes.
- Inner (`kind == 2`) and shell (`kind >= 3`) layers are drawn in the same pass. They are kept out past 50 and 110 blocks
  (`kind == 2 && dist > 50.0`, `kind >= 3 && dist > 110.0`). Each extra layer is more fragments shaded.
- The 8 Dec render audit measured one PC run: GPU frame p99 median 2.12 ms to 4.26 ms on `leaves_forest_edge` after the
  third layer landed (#702). The range also held other merges, so the layer is a suspect, not proven.
- Leaves are 56% of quads on the PC audit (5 Dec), and 915k of 1.63M quads on 6 Dec.
- Fix options, none done yet: (a) decide the default with the existing `TERRANE_INNER_DEPTH=2` A/B; (b) move the hole
  test before the hash work so discarded fragments skip `leaf_texels` and `hash3`; (c) cull whole leaf chunks at distance
  sooner. (a) needs a PC run; (b) is look-neutral and measurable on the PC only.

### 2. Lantern light per fragment (`lamp_light`, `shader.wgsl` around line 143)

- Every shaded fragment loops over 16 lamp slots. A slot in reach runs `lamp_visible`, which samples the occupancy grid
  `LAMP_SAMPLES` = 8 times along the path to the lamp.
- Cost scales with the number of lamps in reach, not screen size. A village street is the worst case.
- Look-neutral options: skip the loop entirely when `g.env.x` (lantern gain) is zero or no slot has `w > 0`; precompute the
  visibility per block face on the CPU. Only the first is safe to do without changing output. Not done.

### 3. Shadow map (`render/shadow.rs`, `shadow()` in `shader.wgsl` around line 85)

- The shadow map is 4096 x 4096 and redrawn only when `shadow_key` changes. That is already throttled.
- Per fragment the shadow lookup is one hardware compare tap (`textureSampleCompareLevel`). That is cheap per pixel.
- Cost is the depth pass itself, which is redrawn each time the box moves 16 texels (about 2.3 blocks). A bigger
  `SHADOW_STEP` would cut redraws but changes when shadows update, so it needs a look check. Not changed.

### 4. Sky and water

- The sky runs last with a depth test, so it only fills empty pixels. Good.
- Water and glass are their own pass (`water.wgsl`, 353 lines). Not read in depth in this audit; a follow-up.
- The glass menu blur runs on the finished frame every frame while a menu is open. Cost unknown on the PC.

## Already in place

- `TERRANE_GPU_TIME=1` prints GPU time per timed pass (`gpu_time.rs`, needs `TIMESTAMP_QUERY`). Timing exists; use it
  for the PC runs before and after each fix.
- Shadow skip (`shadow_key`), GPU culling with indirect draws, and frustum culling are on by default.

## What is not done, and why

- No shader or pass change is made in this PR. Each candidate above changes either the look or needs a PC A/B before it
  can be called a win, and this box cannot time the GPU.
- wgpu 30 (PR #785, `upgrade/wgpu-30`) is open and blocked. Its passes would need a rebase once it lands; this audit does
  not depend on it.

## Next, in order

1. PC: `leaves_forest_edge` with `TERRANE_INNER_DEPTH=2` and default, 3 runs each, with `TERRANE_GPU_TIME=1`.
2. Code: the lamp-loop early exit in `lamp_light` (look-neutral by construction; check the capture diff is pixel-identical
   on the lantern preset).
3. Code: hole test before hashing in `fs_leaf` (look-neutral; PC bench).
4. Read `water.wgsl` and the glass blur for a second audit pass.

Measurements: none in this PR. Machine for any future number: PC, RTX 3060 Ti, driver 621.01, with core count and seed
written down.
