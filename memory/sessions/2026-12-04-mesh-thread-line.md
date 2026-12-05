# Mesh thread count printed at start

Thread: "Speed up launch, menus and play". Start: main 2dcc9e6.

## Made
- `worker.rs` (`worker`): one stderr line when the world thread starts, `mesh threads: N (batch B)`. N is the count
  the mesher will use (`TERRANE_MESH_THREADS`, the launcher's Worker threads setting, or the automatic default).
- Why: the Mac thread found no line showing which count a run used, so the Worker threads check could only be
  read from thread counts sampled from outside the process.

## Verified
- `cargo build --release -p orvale_game` (the game binary `terrane_app` is built by that package). Ran it under
  xvfb with `TERRANE_MESH_THREADS=3`: the line printed `mesh threads: 3 (batch 32)`.
- `cargo test --release -p terrane_app`: passes. `cargo fmt --all -- --check`: clean.

## Not verified
- Not run with the launcher's Worker threads setting (the launcher sets the same variable, read on main in #268).
- Not seen running. The line goes to stderr, so the launcher hides it on Windows (no console). Run the game from a
  terminal to see it.

## Next
- The plant-preset main-thread stalls (cpu_max 0.8 to 1.6 s with recv, pump and submit near 0) are not explained.
