# Speed up world loading: batched meshing on several threads

## Made
- `terrane_core::par::par_map`: std-only parallel map, input order kept, items taken from a shared counter.
- `World::prepare(positions, threads)`: loads saved edits, reads the generated-chunk cache (serial, one file),
  generates the misses in parallel, then keeps the chunks in memory with their edits applied.
- `World::padding_positions(pos, open)`: the chunks a mesh reads, so a batch can prepare them first.
- `World::shared()` returns `Shared<'_>`: a borrowed view (generator, memory copies, edits) that several threads
  can read. It leaves out the cache and save file, which are not thread-safe. `Shared::chunk`, `padded`, `mesh`.
- `World::padded` and `World::mesh_seams` now prepare and then read through `Shared`. Same signatures, same output.
- `terrane_app::mesher` (new): `build` prepares a batch, then meshes, expands, makes water and props, and packs
  each chunk on its own thread. Results come back in batch order as `Built`. `threads()` = logical cores - 2,
  clamped to 1..6. `BATCH` = 32.
- `worker.rs`: the 12-chunk loop is now one batch. Sends are in batch order: `Solid` (finest only) then `Mesh`.
- `bin/parbench` (terrane_core): times the batch pipeline at several thread counts, with warm-cache runs, and
  checks every run gives the same faces.

## Verified
- `cargo test --release -p terrane_core`: all pass, including new `tests/shared.rs` (threaded and one-thread
  batches equal one-chunk-at-a-time meshes with player edits; a 1-byte budget gives the same meshes; prepared
  chunk holds the edit).
- `cargo test --release -p terrane_app`: 57 pass.
- `cargo test --release -p terrane_core --lib par`: order and empty-input tests pass.
- `cargo fmt --all`: clean.
- Bench, seed 7, view radius 6, 5 levels (3,056 chunks), 4-core Linux box (generate + mesh, no GPU):
  1 thread 3.07 s, 2 threads 1.71 s, 4 threads 0.89 s (about 3.5x). Face checksum 1,211,721 at every count.
  Warm cache: 1.08 s on 1 thread, 0.34 s on 4 threads.
- `cargo build --release -p terrane_app` builds on Linux.

## Not verified
- Not seen running. No window, no GPU, no capture run in this session.
- Windows and macOS builds were not run here. CI will check them.
- The PC's core count (24 threads) was not measured. The cap of six threads was chosen by reading, not measured.
- The cache is still read serially in `prepare`. Warm loads on many cores are limited by that.
- Expand, water and collision are not in `parbench`; only the core part is timed.

## Next
- Sprite and glass hooks (coordinator) rebase onto `mesher::build_one`: each chunk's result is built in its
  own thread and sent in batch order. Level-0 columns come from `Shared::gen()`.
- Parallel cache reads if warm loads on the PC are still limited by `prepare`.
- Capture run on the PC with `TERRANE_CAPTURE_NOIMAGE` to time poses before and after.
