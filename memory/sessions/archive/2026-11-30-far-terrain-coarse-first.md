# 2026-11-30: far terrain built coarse-first (branch `claude/project-thread-wrib1v`)

Made
- `lod::load_order(cam, chunks)`: the build order. Tier 1 is the full-detail chunks in the 3 by 3 columns
  around the camera. Then the coarsest level first, down to level 1. Within a tier, nearest first. Ties fall
  back to position, so the order never depends on input order. Replaces the old `dist >> 2*lod` bias.
- `terrane_app` `worker`: builds the queue with `lod::load_order` and reverses it, since `pop` takes from the
  end. No other change in `main.rs`.
- `gen.rs` `cell_is_dry` (far tree pass, levels 3 and up): reads `terrain.height` directly instead of building
  a full `tree_column` for each of the 256 fine columns under a coarse beach cell. A column's height is
  `height(x, z).0.floor()`, so the answer is the same. This was about 95% of level 3 and 4 generation time.
- `bench`: a third phase builds the view in each order, on one thread, and reports the time until the ground
  around the camera is done, the horizon (level 3 and up) and level 2 and up. Also time per level.
- `tests/load_order.rs`: permutation, ground first, levels coarse to fine, nearest first within a level, and
  the same order for shuffled input.

Verified
- `cargo test --release -p terrane_core`: all pass, including the 5 new tests.
- Output unchanged by the `cell_is_dry` change: a fingerprint of `generate().to_dense()` over 53,165 chunks
  (levels 0 to 4, 5 seeds, 4 camera spots) matches before and after (`4806b9a052dde8db`).
- `cargo build --release -p terrane_app`: builds on Linux here (wgpu 24).
- `cargo fmt --all`: clean for the changed files.
- Bench, seed 7, camera at the origin, one thread, Linux container (not the PC):

  | order | ground s | horizon (level 3+) s | level 2+ s | all s |
  | --- | --- | --- | --- | --- |
  | old distance bias, before this PR | 1.49 | 8.75 | 8.76 | 8.76 |
  | old order, with `cell_is_dry` fix | 1.02 | 5.20 | 5.20 | 5.21 |
  | coarse first, with both changes | 0.08 | 2.18 | 3.09 | 5.22 |

  Per chunk after the fix: level 0 1.0 ms, level 1 1.6 ms, level 2 1.9 ms, level 3 2.5 ms, level 4 9.2 ms.

Not verified
- Not seen running. No GPU here, and apt could not install software Vulkan, so the capture presets were not run.
  Check on the PC: the ground under the camera appears first, then the horizon. Expect a hole of sky around the
  player until the level 2 and 1 rings arrive (level 2 is done at about 3 s on this box, level 1 at about 5 s). If that looks bad, the fix is to pull the
  level 1 ring nearest the player forward. That is a choice to make after looking, not a guess now.
- The bench is one thread. The app's world thread is also one thread, so these numbers apply to it. A worker
  pool (stress-test thread) would divide them.
- Still open: level 4 is 9 ms per chunk, and most of it is still the far tree pass on dry beach cells (256
  height calls each). The next cut is to sample beach height on a coarser grid for far levels, which changes
  output, so it needs a look first.
- The target of about one second for the horizon is not met yet: 2.2 s single-thread here.
