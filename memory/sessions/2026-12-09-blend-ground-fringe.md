# Session: connected ground fringe (part 1)

## Made
- `crates/terrane_core/src/blend.rs`: `top_fringe` finds, for an exposed top face, which side and corner cells hold a
  higher-ranked ground block, and which block's pattern spills over. Ranks are one byte per block id, 0 = never blends.
  All-zero table = no spill, so output is unchanged.
- Registered in `lib.rs`. Nothing calls it yet.

## Verified
- `cargo fmt --all -- --check` clean. `cargo test --release -p terrane_core`: all suites pass (269 unit tests in the
  main lib, including the 6 new blend tests).
- Compiled on Linux only. No GPU run, no capture.

## Not verified
- Nothing visible changes yet. The mesher, quad packing and shader are not touched.

## Next
- Part 2: call `top_fringe` from `mesh_padded_opts` for top faces only, include the mask and `from` id in the greedy
  merge key (split quads where they change), store them in a parallel array like `water_corners`, behind a toggle.
- Part 3: carry mask and id into the vertex (blue bits 0-1 and alpha are the candidates; check the expander in
  terrane_app first), and draw the fringe in `surface()` in shader.wgsl.
- Part 4: bench mesh cost before and after, captures of grass over sand, dirt and stone.
- The blend rank table belongs to the game (orvale_core), handed to the mesher the way the block art table is.
