# Performance inventory: what exists, what was measured, what is next

Thread: "Speed up launch, menus and play". This file is the inventory the thread was asked to share. It lists each
performance system once, with how it was measured here, so the next thread does not repeat the search.

## Measured on this box (Linux, 4 cores, no GPU driver; seed 7 unless noted)
- Generation, level 4 chunks: 5.2 to 1.3 ms a chunk (#263). Level 0 is about 0.24 ms a chunk.
- Drop outline, grass tuft: 43 to 23 us a call on the pre-#262 code. Main's set-based outline (#262) replaced it, so the
  fix is already on main and was not re-measured.
- Software renderer (lavapipe under Xvfb): the spawn plus far-view captures ran at 4 to 10 fps, with submit and
  present times of 120 to 250 ms. That is the software GPU, not the game. CPU-side numbers from it are not usable for
  frame time. Use it only for world streaming counts (chunks, msgs), and take frame time from the PC.

## Systems and their state
| System | Where | State |
| --- | --- | --- |
| Parallel generation and meshing | `mesher.rs`, `World::prepare`, `par.rs` | Done; cache read in `prepare` still serial |
| Generated-chunk disk cache | `gencache.rs` | Done; a slow disk is invisible to the frame log (audit note) |
| Column cache | `gen.rs` `columns` | One Mutex; cleared whole when full (2,048 sets) |
| Tree-column cache | `gen.rs` `tree_column` | 16 shards (#154) |
| Far forest | `gen.rs` `far_carpet` | Checks reordered (#263) |
| Shared buffers | `pool.rs` | Done |
| Mesh / greedy / occlusion | `terrane_core/src/mesh.rs` | Bit-mask passes (#168, #171) |
| Props (plants, sea) | `terrane_props` | One instance buffer per chunk; upload budget 1.5 ms a frame |
| Drop and held-item models | `hud/model.rs`, `draw_drop`, `draw_held` | Outline set-based on main (#262). Look, boxes and outline still rebuilt every frame |
| Item icons | `hud/model.rs` `ICONS` | Thread-local cache by key, baked once |
| Sprite and look tables | `orvale/item_look.rs`, `ground.rs`, `sea_props.rs`, `changelog.rs` | `OnceLock` built once. `sea_props::sways()` allocates a Vec per call |
| Glass blur | `terrane_ui/src/glass.rs` | Runs every frame the glass is drawn; no caching of the blurred world |
| Shadow map | `render/shadow.rs` | Redrawn only when the key changes |
| Title panorama and chunks | `app/frame.rs`, title chunk loading | Not measured |
| Sound limiter | `terrane_app/src/sound*` | Not measured |

## Repeated patterns (candidates for one shared utility, not built)
- Bounded map cleared when full: `gen.rs` (columns, trees), and the BTreeMap of `(Buffer, u32)` per chunk in
  `glass.rs`, `water.rs` (twice) and `pool.rs`. One small generic helper in `terrane_core` would cover the
  core caches; the GPU maps would stay in `terrane_app`.
- Build once behind `OnceLock`: five places in `orvale`. Already the same pattern.
- Thread-local keyed texture cache: `hud/model.rs` only.

## Not done, and why
- Caching per item the drop and held-item look: the key must cover the whole look, and gear looks may depend on
  more than the item id. Needs a check against `item_look::of` first.
- Level-0 generation: the remaining cost is noise (`noise::value`, about a third) and the 32 KB dense buffers in
  `build` and `plant_trees`. Changing noise is not bit-identical in general; reuse of buffers would be.
- Launch and menu timing: needs the PC. The software renderer cannot time it.

## PC confirmation still needed
- `parbench 7 1,2,4,8,16,22` on main after #263.
- A settled frame log on a plant preset (drops in view matter for the outline and the #262 culling).
