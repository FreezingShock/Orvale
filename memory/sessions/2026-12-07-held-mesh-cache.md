# Session 7 Dec 2026: cache the held-block mesh and hide unseen shell faces

## Made
- `hud/model.rs`: `held_mesh(stack)` builds a held item's boxes, face mask and grip once per item (thread-local cache,
  like `drop_mesh`). `draw_held` uses it and `Frame::boxes_faces`.
- `hide_shell_faces`: a block's plate hides its inward face and any edge that meets another plate on the same face.
- `held_block_bench` (ignored test): CPU time per held frame, run with `-- --ignored --nocapture`.

## Verified (and how)
- Bench, same machine, release build, 200 frames each (`held_block_bench`):
  - brick: 0.611 ms, 46,440 verts before, 0.089 ms, 9,900 verts after.
  - coal ore: 0.484 ms, 25,920 verts before, 0.057 ms, 6,078 verts after.
  - trunk: 0.346 ms, 25,992 verts before, 0.061 ms, 5,880 verts after.
- Captures after the change (headless llvmpipe): held coal ore, diamond ore, trunk, chest look the same as the PR 574
  captures, no holes.
- `cargo test --release -p terrane_app`: 242 pass.

## Not verified
- GPU: the bench is CPU only. Upload size per frame falls with the vertex count; not measured on the GPU.
- Items other than block plates are unchanged: `hide_shell_faces` only runs for `Form::Block`.

## Next
- Bench on the PC once the GPU check runs.
