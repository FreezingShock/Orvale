# Rendering roadmap: transparency, detailed sprites, underwater

Status (4 Dec 2026, read from `main` at `9d9091c`):

| Section | State |
| --- | --- |
| S1 pass split, S2 bench counts, S3 glass block and quads | Built in `terrane_core` (`Mesh.cutout`, `Mesh.glass`). |
| S4 leaf cutout | Built: `fs_leaf` in `shader.wgsl`, `leaf_pipeline` in `render/setup.rs`. |
| S5 glass renderer | Built 4 Dec in `glass.rs` (vertices from `Mesh.glass` in `mesher.rs`, pass in `water.rs`, shaders in `water.wgsl`). Not seen running. Worldgen still places no glass, so nothing shows yet. |
| S6 detailed sprites | Templates in `crates/orvale/src/sprites.rs`, `terrane_props` built. Not wired: the app creates no `PropLayer`. |
| S11 seabed props | Not started. `water.rs` still has its own prop pipeline. |
| U1 underwater fog and tint | Built (`under_mix`, `cam.w`). |
| U2 light shafts | Built 4 Dec (PR #146, merged), not seen running. See `memory/decisions/2026-12-04-light-shafts.md`. |
| U3 caustics | A caustic term exists in `water.wgsl`. Not checked against the spec above (it is in `water.wgsl`, not `shader.wgsl`). |
| U4 surface from below | First cut in `water.wgsl` (`fs_surface`, Snell window). |

Each section below is meant to run as its own thread, with its own files and a brief that stands on its own. Read
`CLAUDE.md`, `PITFALLS.md`, `docs/WORKFLOW.md` and `docs/engine/FINE_VOXELS.md` before starting any section.

Every cost figure here is an estimate from reading the code. Nothing has been measured or seen on a GPU.
Each section says how to measure its cost.

**Priority (30 Nov, from Nate): underwater first.** Order: U1 depth fog and tint, U2 light shafts from the
surface, U3 caustics on the seabed, U4 the surface seen from below. Then S1 to S6 and S11, in the order of section 3.
Underwater does not wait for the `main.rs` split. Its only `main.rs` change is one line that sets `Globals.cam.w`.

## 1. Where things stand (read from the code at `2db3759`)

- **Solid world** (`shader.wgsl`, `world_pipeline`): one opaque pass. Greedy-merged quads, 16 bytes per
  vertex (`Float32x3` position, `Unorm8x4` colour with the face direction in alpha). Leaves are ordinary
  solid blocks: `Leaf`, `LightLeaf`, `PineLeaf`, `AutumnLeaf`, `GoldLeaf` in `block.rs`. Solid faces are
  dropped between two solid blocks (`mesh.rs` `is_open`: only air and water let a face through).
- **Water** (`water.rs`, `water.wgsl`): one translucent surface quad per column, `ALPHA_BLENDING`, depth
  write off. Seabed props use their own fine-voxel pipeline inside `water.rs` (`PropVertex`, 20 bytes,
  `REPLACE` blend).
- **Fine voxels** (`terrane_core::fine`, `terrane_props`): built and tested (PR #18), not yet drawn. The
  app does not create a `PropLayer` because it waits for the `main.rs` split.
- **Culling is off** everywhere. `make_pipeline` uses `PrimitiveState::default()`, so back faces are drawn.
  Anything that looks solid from outside also shows its far side through holes.
- **No glass block.** No underwater handling: the camera uses the same fog and no tint when below
  `SEA` (47, `terrane_core/src/lib.rs`).
- **Blocks** are one byte each, `COLORS` has 31 entries. Adding a block means a new variant and a new
  `COLORS` entry.
- **Pass order** in `main.rs` `render`: shadow pass (lod 0 and 1 only), then the main pass: sky, world, water
  (props, then surface).

## 2. Decisions in this roadmap

| # | Decision | Why |
| --- | --- | --- |
| D1 | **Leaves: procedural cutout, not blended.** Leaves stay solid blocks. Their faces get a hash mask on a 1/10-block grid in the fragment shader, and fragments outside the mask are discarded. No texture. | No sorting, depth writes stay on, the holes match the fine-voxel scale, and the greedy merge still works because the mask uses world position. |
| D2 | **Leaves: no fine-voxel canopy on every leaf block.** Rejected as the default (see section 5). | A 10x10x10 leaf cluster at 40% fill gives about 1,400 exposed faces per leaf block (estimate), against 6 for a cube. That is about 240 times the triangles per block. |
| D3 | **Glass: a real translucent pass.** Its own list and its own shader, drawn after the opaque world, back to front per chunk, depth write off. | Glass is a few planar quads, so sorting is cheap. Sorted blending is the simplest correct option for this count. |
| D4 | **No OIT (order-independent transparency).** | It needs extra render targets and a resolve pass. Not needed while glass is sparse. Revisit only if sorted glass shows errors on the PC. |
| D5 | **Underwater: fog, tint, a surface-from-below band, and caustics.** No refraction, no planar reflections. | Refraction needs a full-frame copy each frame. Planar reflection needs a second scene pass. Both cost more than the look is worth right now. |
| D6 | **Sprites: fine-voxel templates through `terrane_props`.** Game sprite data goes in `crates/orvale`, not in `terrane_core`. | `terrane_props` already instances templates per chunk. Game data belongs to the game, per `CLAUDE.md`. |
| D7 | **Pass split first.** `mesh.rs` emits separate lists (opaque, cutout, glass, water). Nothing draws differently until the new passes exist. | Every visual section needs it, and it can be done with no GPU and no `main.rs` edit. |

## 3. Dependency map

```
S1 pass split (terrane_core mesh.rs)  ─┬─> S3 glass block + glass quads ──┐
                                       ├─> S4 leaf cutout (renderer) ────┤
                                       └─────────────────────────────────┼─> S5 glass renderer
S2 bench counters + vertex budgets (no deps)                              │
                                                                           │
main.rs split (pending, another thread) ──> S4, S5, S6 wiring, S7 camera call
S6 sprite templates (crates/orvale, no deps) ──> S6 wiring (needs split) ──> S11 seabed props onto terrane_props
U1 underwater state + depth fog (water.wgsl, shader.wgsl fog branch via seams thread, one main.rs line) ──> U2 light shafts, U4 surface from below
U3 caustics (shader.wgsl fs_main block, after seams thread)  (independent of the rest except the seams merge)
```

**Can start now:** U1 (its one `main.rs` line is `Globals.cam.w`; the split thread absorbs it if the split lands
first), S1, S2, S6 (library content only). U3 once the seams thread's shader change has merged.

**Wait for the `main.rs` split:** the wiring half of S4, S5, S6, S7.

---

## Section S1: pass split in the mesher (foundation)

**Goal.** `Mesh` gives four lists instead of two: `solid` (opaque), `cutout` (leaf faces), `glass`
(empty until S3) and `water`. The renderer still draws the same picture, because `cutout` is drawn with
the solid shader until S4 lands.

**Owns:** `crates/terrane_core/src/mesh.rs` (`Mesh`, `mesh_padded_depth`, `is_open`, a new `leaf_quads`
step), and the tests in that file. Adds `pub fn is_leaf(b: u8) -> bool` to `block.rs` (keep the edit small:
one function, no change to the enum).

**Does not touch:** `mesh_open` and the side walls (seams thread), `gen.rs`, `shader.wgsl`, `main.rs`.

**Brief.**
1. Add `cutout: Vec<u64>` to `Mesh`. Leaf faces go there, not into `solid`. A leaf face is a face whose
   block is a leaf. Keep the same greedy merge, but merge leaves only with leaves of the same block type,
   as solid blocks already are.
2. Keep the existing rule for visibility. A leaf face is drawn when the neighbour is air, water, or any
   non-leaf solid block. Leaf-to-leaf faces are still dropped, because the mask gives the canopy its holes
   and the interior is hidden anyway.
   **Check this against the look:** with leaf-to-leaf faces dropped and no culling, a hole shows the far
   shell from its back side. That is acceptable. If it is not, S4 owns the fix.
3. Packing: the same `u64` layout as `pack`. Do not change the layout.
4. Tests in `mesh.rs`: a column of leaves with air on top gives leaf quads only in `cutout`. A leaf next to
   stone still draws its face. Total visible area of leaves equals the old solid total for the same
   block set (a regression check that nothing was lost).

**Verify:** `cargo test --release -p terrane_core`, `cargo build --release -p terrane_app`. Run `bench` before
and after and record the chunks per second in the session log. The change should be neutral.

**Not seen running.** Say so in the PR.

---

## Section S2: measuring before and after

**Goal.** `bench` reports numbers that the other sections can compare against: quads and vertices per list,
and the time to mesh a view. This is item 1 of `docs/engine/PERFORMANCE.md`, scoped to rendering.

**Owns:** `crates/terrane_core/src/bin/bench.rs` only. Add the counts; no change to the timed paths.

**Brief.**
1. Print, per run: total solid quads, cutout quads, glass quads, water quads, and the bytes they take at
   16 bytes per vertex and 6 vertices per quad (the current `expand`).
2. Add a test in `terrane_core/tests/` that fails if any fine-voxel template is over a budget of 6,000
   vertices (about 1,000 exposed faces). Budgets are checked on the template, not on the scene.
3. Print the same counts per chunk for the view.

**Verify:** `cargo run --release -p terrane_core --bin bench -- 7`. Paste the output in the session log.

---

## Section S3: glass block and glass quads

**Goal.** A `Glass` block that is solid for the player and the world, but gives a glass list in the mesher.

**Owns:** `crates/terrane_core/src/block.rs` (add `Glass` as the last variant, add one `COLORS` entry, so
the array becomes 32 long; update the array length). `mesh.rs` only for the glass step. Depends on S1 being
merged.

**Brief.**
1. `Glass` goes at the end of the enum so existing byte values do not change. Colour: pale blue-grey, from
   the palette in `docs/game/BRAND_DIRECTIONS.md`. Check the colour in the brand file before setting it.
2. A glass face is drawn when its neighbour is air or water. A glass face against another glass block is
   dropped. A glass face against a solid block is drawn.
3. Glass quads: greedy-merge per block type and per plane, like solid blocks. Keep them in `Mesh.glass`.
4. Water next to glass: the glass face is drawn, and water is drawn in its own pass after it. Note this in the
   code comment.
5. Tests: a single glass pane gives 2 quads (front and back, with culling off), a glass cube's interior gives 0.

**Not in S3:** rendering (S5), shadows (glass casts none), placement in worldgen (a village or landmark
owner does that later, through its own brief).

---

## Section S4: leaf cutout (renderer)

**Goal.** Leaves show holes at the fine-voxel scale, with no extra triangles.

**Owns:** new files `crates/terrane_app/src/leaves.rs` and `crates/terrane_app/src/leaves.wgsl`. The `main.rs`
wiring waits for the split. The shadow pass change is a hand-off to the shadows thread (item H-S).

**Shader rules (in `leaves.wgsl`).**
1. Copy `sky`, `fog`, `shadow` and the `Globals` struct from `shader.wgsl`. WGSL has no include, and the
   existing copies are the pattern. Note that the copies must match; put a comment at the top saying so.
2. The mask. Take the vertex world position `p` (block units). The face direction gives the two in-plane
   axes. Let `c = floor(p_in_plane * 10)` (10 cells per block, the fine-voxel grid). Hash `c` plus the face
   index. Discard the fragment when the hash is above `keep`.
3. `keep` starts at 0.70 (about 30% of the face is a hole). Tune by eye on PC captures. It is a constant, not
   a uniform, until tuned.
4. Distance fade, to stop shimmer when cells are smaller than pixels: `keep = mix(keep, 1.0, smoothstep(24.0, 60.0, dist))`.
   `dist` is the distance from the camera to the fragment, in blocks. Above 60 blocks the leaf is solid.
5. Same flat colour and face shading as `shader.wgsl`. Do not add a second colour.

**Pipeline.** Depth write on, depth compare `Less`, no blending. Drawn in the main pass after the world and
before water. The discard disables early depth rejection for leaf pixels. That cost is real but limited to
leaf pixels (estimate; measure with a GPU timer or by toggling the mask in a capture).

**Hand-off H-S (shadows thread).** Leaf faces should cast shadows with the same mask, so the shadow holes
match the canopy. Ask the shadows thread to add a shadow variant that takes the mask. Until then, leaves cast
solid shadows. Name this in the PR.

**Verify:** `terrane_props`-style naga test: parse and validate `leaves.wgsl` with naga 24 in a test in
`terrane_app` (dev-dependency only). Build. Capture at near, mid and far distance with the existing
capture-mode presets (`docs/WORKFLOW.md`). The PC thread looks at the captures.

---

## Section S5: glass renderer

**Goal.** Glass panes draw in a sorted translucent pass.

**Owns:** new files `crates/terrane_app/src/glass.rs` and `glass.wgsl`. Wiring waits for the split and for S3.

**Brief.**
1. Shader: copy the fog and sky from `shader.wgsl`. Output is the glass colour at alpha 0.35, plus a sky-coloured
   edge term: `alpha = mix(0.35, 0.8, pow(1 - |n.dot(view)|, 3))`. That is grazing-angle reflection with no
   texture. Fog blends into the sky colour as everywhere else.
2. Pipeline: `ALPHA_BLENDING`, depth write off, depth compare `Less`. Drawn after the solid world and before water.
3. Ordering: each frame, sort chunks back to front by the distance from the camera to each chunk's box, the same
   `distance_to_box` already in `terrane_core::fine`. Inside a chunk, sort quads by distance to the camera only when
   the chunk has fewer than 2,000 glass quads. Above that, keep the mesh order and accept the error.
4. CPU cost: a sort of a few thousand keys per frame. Measure it with `Instant` around the sort.
5. Glass is drawn with culling off, so both sides show.

**Verify:** naga test, build, capture a view with a glass wall in front of a plaza or a glass block cluster.
The PC checks the order by looking for a wrong layer.

---

## Section S6: detailed sprites through `terrane_props`

**Goal.** Flowers, ferns, grass tufts, and later village props and critters are fine-voxel templates in
`terrane_props`, drawn from the library.

**Owns:**
- Sprite data: new `crates/orvale/src/sprites.rs` (game data). `crates/orvale/Cargo.toml` gets
  `terrane_core = { path = "../terrane_core" }` (the only new dependency; say so in the PR).
- Wiring: `main.rs`, after the split (`PropLayer::new`, `write_globals`, `set_chunk`, `draw` as in
  `docs/engine/FINE_VOXELS.md` "Wiring").

**Brief.**
1. Templates follow `docs/game/FOLIAGE.md` silhouettes (the game's own spec). Each template is a list of
   `Voxel { x, y, z, rgb }` on a 10x10x10 grid (flat palette, no textures). A sprite must stay within its grid.
2. Budget: each full-detail template under 6,000 vertices (S2's test). Each half-detail template is generated by
   `fine::coarse`. Check both.
3. Wiring waits for the split. The sprite data and its tests can merge before that.
4. Do not change `terrane_props` drawing code in this section. Its owner is the props work; send changes through
   that thread.

**Verify:** `cargo test --release -p orvale` (a template-count and budget test), build. Capture the spawn plaza
after wiring (PC).

---

## Section U1: underwater state and depth fog (priority 1)

**Goal.** Underwater the view turns to murk. Fog thickens with distance and with depth, so the seabed fades to a
deep blue-teal within about 40 to 60 blocks, and the far terrace edges blur out instead of reading clear. The
reference is Nate's underwater capture of 30 Nov (`underwater.png`, attached in the thread): the far terraces
are still crisp and the haze is only a slight blue tint.

**Owns:** `crates/terrane_app/src/water.wgsl` (fog in the prop and surface fragments), and the one-line `cam.w`
write in `main.rs` (absorbed by the split if it lands first). `shader.wgsl` fog goes through hand-off H-SE.

**Brief.**
1. Flag: `main.rs` writes `g.cam.w = 1.0` when `pos.y < SEA`, else `0.0`. `cam.w` is unused by every shader today
   (checked: `shader.wgsl`, `water.wgsl`, `fine.wgsl`), and `Globals` keeps its 208-byte layout. No new binding,
   no new buffer.
2. Depth fog, the same function in `shader.wgsl` `fs_main`, `water.wgsl` and `fine.wgsl`:
   `k = UNDER_DENSITY * (1 + 0.03 * max(0, SEA - y))`, `fog = 1 - exp(-k * dist)`. The density grows with depth
   below the surface, so the deep seabed darkens faster than the shallow sand. Start at `UNDER_DENSITY = 0.03` per
   block and tune on captures. The fog colour is a deep blue-teal, about (0.10, 0.34, 0.42), which stays far from
   black. Decided (30 Nov): teal fog and water tint. Lit surfaces keep the blue-purple shade, never black (`CLAUDE.md`).
3. The seabed is opaque, so its fog is in `shader.wgsl` `fs_main`, the seams thread's file. Add the fog branch as a
   hand-off (H-SE) with the exact snippet, or land it after their merge. Water and props are in `water.wgsl`, owned
   by this section.

**Verify:** build, naga test of `water.wgsl`, capture a view from 2 blocks under the surface (PC).

---

## Section U4: surface seen from below (priority 4)

**Goal.** Looking up from underwater, the surface reads as a bright band with a clear window of sky. The window
has a sharp edge.

**Owns:** `water.wgsl` (`fs_surface`). Depends on U1 (the `cam.w` flag).

**Brief.**
1. The critical angle for water is about 48.6 degrees (refractive index 1.33). Compute `cos_crit = 1 / 1.33` in the
   shader as a constant. For a view ray below the surface, if the angle to the surface normal is below the
   critical angle, show a sky-coloured window (the sky colour at that direction, dimmed). Outside it, show a
   flat reflected water colour.
2. The edge is a smoothstep of 0.02 wide so it is not aliased, not a blur.
3. Cost: one dot product and a compare per surface fragment. Estimate only; the surface is already one quad per
   column.

**Verify:** capture from underneath (PC).

---

## Section U3: caustics on the seabed (priority 3)

**Goal.** Blocky light patterns on the seabed, on the seabed blocks under the water. The reference shows
"blocky caustics" (`REFERENCE_DISSECTION.md` water row), so the pattern snaps to the block grid.

**Owns:** the caustic term in `shader.wgsl` `fs_main` (a new block of code after the sun term). This is the seams
thread's file. Do this only after the seams thread's change has merged, or as a hand-off.

**Brief.**
1. Caustic value: sum of three sines of `(x, z)` in block units plus `time`, through `abs` and a smoothstep, snapped
   to 1/2-block cells (`floor(x * 2) / 2`). Small amplitude (about 0.12 of the sun term), so it never crosses to black.
2. Apply only when the fragment is at `y < SEA - 0.5` and inside a column with water above it. Use the
   `SEA` constant; no new data. Lakes and dry lowland below `SEA` are a known edge case: check on the coastal seeds
   (2, 8, 21, 29 from `PITFALLS.md`).
3. Time comes from the water clock buffer (`clock.x`). Pass it to `shader.wgsl` through the same bind group the
   water pass already uses, or use the seeded time in `Globals` if the seams thread has one. Do not add a binding
   without asking the seams thread.
4. Cost: a few sines per seabed fragment (estimate).

**Verify:** build, naga test of `shader.wgsl`, capture a shallow seabed (PC).

---

## Section U2: light shafts from the surface (priority 2)

**Goal.** Sun shafts reaching down from the surface in shallow water, seen from underneath.

**Owns:** `water.rs` (a shaft list per chunk), `water.wgsl` (an additive shaft pipeline). Depends on U1 (the `cam.w`
flag). Shafts draw only when the camera is underwater, so they cost nothing from above.

**Brief.** Shafts are translucent quads, deterministic from the seed and the column cell (no neighbour reads, per
`CLAUDE.md`). Each is a thin vertical quad angled toward the sun, drawn with additive blending and depth write off.
Keep the count per chunk under 64. Do not use screen-space god rays: they need a full-screen ray march.

---

## Section S11: move seabed props onto `terrane_props`

**Goal.** One fine-voxel path, not two. `water.rs` currently has its own `PropVertex` pipeline for rocks and seagrass.

**Owns:** `water.rs` (remove the prop pipeline once `terrane_props` draws the same props), `water.wgsl` (the prop
functions). Depends on S6 wiring and on the water thread's agreement.

**Brief.** Port the seabed props to `Library` templates with the same wind sway. Sway is per vertex (`sway` at the
tip), so it needs an animation field in `terrane_props`. Add that in `terrane_props` (its owner's file), not in
`water.rs`. Check the look against the current capture before removing the old path.

---

## 4. Hand-offs to other threads

| ID | To | Item |
| --- | --- | --- |
| H-S | shadows thread | Leaf and glass shadow variants. Leaves cast the same mask (S4). Glass casts none. |
| H-W | water thread | U1 `water.wgsl` fog; U2 shafts; U4 surface from below. |
| H-SE | seams thread | U3 caustic block and U1 seabed fog branch in `shader.wgsl` `fs_main` (a few lines, reading `g.cam.w`). Sequence after their merge. |
| H-M | `main.rs` split thread | Wiring points: leaves pass (S4), glass pass (S5), `PropLayer` (S6), camera height call (S7). |

## 5. Rejected or deferred, with reasons

- **Fine-voxel canopy on every leaf block.** About 240 times the triangles per block (estimate, D2). Use only
  for a few landmark trees if the look needs it, and only with a budget test.
- **OIT.** Extra render targets and a resolve pass. Not needed for sparse glass (D4).
- **Refraction under water.** Needs a full-frame copy each frame. Not now (D5).
- **Planar reflection on the surface.** A second scene pass. Use the Snell window and a flat tint instead (U4).
- **Screen-space god rays.** Full-screen ray march. Use shafts (U2).
- **Textures.** Not allowed. Every effect above is procedural.

## 6. Open questions for Nate

1. Leaves as holes (D1), or keep leaves solid and only add the detail through props? Holes are the recommendation;
   it changes how trees look from every distance.
2. Underwater colour: decided (30 Nov). Teal fog and water tint, blue-purple shade on lit surfaces, never black.
   No question for Nate.
3. Glass: should it show a faint sky reflection at grazing angles (S5, recommended), or stay flat?

## 7. Not verified

- All costs are reading estimates. The exposed-face count assumes 40% fill.
- No section has been compiled or seen running. Every PR must say so.
- The 48.6 degree critical angle is the standard value for water (refractive index 1.33), not from a project source.
