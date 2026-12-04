# 2026-12-04: dark slivers in underwater_shafts (cause, fix, capture toggle)

Thread: "Advance the rendering roadmap". Branch `claude/project-thread-jv4gna`, from main at 0b9ad2f (after #167).

## Asked
Nathan approved fixing the render bugs. The PC reported dark slivers in the top half of the `underwater_shafts`
capture, still there after #149. Find the cause, and add a `TERRANE_SHAFTS` toggle so the PC can compare two
captures on the same commit (there is no pre-#146 baseline).

## Cause
The grey "ceiling" over the top half of the view, and the slivers in it, are triangles of the opaque world pass
drawn back-facing. Two things combine:
1. Every render pipeline used `PrimitiveState::default()`, which has no culling, so back faces were drawn.
2. In `mesh.rs` `expand`, the two triangles of each rectangle use the same corner order for every face. The corner
   order is counter-clockwise seen from the plus side, which is right for plus faces (`face` even). Minus faces
   (`face` odd: -x, -y, -z) have their normal the other way round, so their front side faced inward.

Experiments (headless capture, lavapipe, same commit, `underwater_shafts`):
- Control (no change): grey top and slivers present.
- Skipping the opaque pass: slivers gone. Skipping shafts, water surface, props, leaves, ground plants or sky: slivers stay.
- Back-face culling on the world pass only: grey top and slivers gone; the seabed and kelp-like plants show.
- Back-face culling plus the minus-face winding flip: the same picture as culling alone at the top, and the lower
  band changes. Some minus faces are visible in that band, so the flip is needed for them to draw correctly.
- Village preset (`village_windows`) with the fix against the control: 21 pixels changed by more than 24 levels.

Not traced: exactly which block faces produce the grey, and why they sit in front of the water. The fix makes them
disappear; it does not explain their geometry. Possibly the underside faces of solid blocks above the eye, but that is
not confirmed.

## Changed
- `terrane_app/src/mesh.rs` `expand`: triangles of minus faces (odd `face`) have their second and third corners
  swapped, so every solid face winds to face out.
- `terrane_app/src/render/mod.rs` `make_pipeline`: new `cull: Option<wgpu::Face>` parameter.
- `terrane_app/src/render/setup.rs`: the solid world pipeline culls back faces. Leaves and the sky pass pass `None`.
- `terrane_app/src/glass.rs`, `terrane_app/src/water.rs` (surface, props, shafts): pass `None`. Their culling is unchanged.
- `terrane_app/src/water.rs`: `Renderer::shafts_on`, read from `TERRANE_SHAFTS` in `new()`. `off` or `0` leaves out the
  underwater light shafts. Unset means on.
- `docs/REFERENCE.md`: `TERRANE_SHAFTS` row.

## Verified
- `cargo fmt --all -- --check`: clean.
- `cargo test --release -p terrane_app`: 94 passed, 2 ignored (after merging main).
- `cargo test --release -p terrane_core`: 133 unit tests pass. One guard test fails: `boundaries.rs`
  `engine_crates_do_not_name_the_game_outside_known_breaks` lists `hud/{craft,mod,model,pack}.rs`,
  `menu/{hub_storage,versions}.rs` and `app/sky.rs`. Those files came in with main, not with this branch, and this
  branch adds no game names to engine code. The failure predates this PR and needs its own fix (move them, or record
  the breaks in `memory/decisions/`).
- Headless captures on the final build: `underwater_shafts` (no grey, no slivers; the seabed and plants show),
  `village_windows` (solid walls and glass, no holes), `plaza` (solid terrain and village, no holes).

## Not verified
- Not seen on the PC. The solid pass now culls, which changes what every chunk draws. It must be checked on the PC
  before merge: `underwater_shafts`, `village_windows`, `plaza`, `leaves`, `underwater_up` and `sea_high`. Look for
  see-through faces on the far side of blocks and for any change in the leaves or the water edge.
- Headless only: lavapipe, not the RTX card.
- Not checked: cave and overhang views, dwarf and actor views, the title panorama.
- The grey's geometry is not traced (see Cause).

## Next
- PC capture pair for `underwater_shafts` with `TERRANE_SHAFTS=off` and the default, plus the presets above.
- If the PC confirms: mark the PR ready. The PR is a draft so it does not merge before that check.
