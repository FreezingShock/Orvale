# 2026-11-30: column cache and writer thread (thread "Cache chunks on disk for instant reloads")

## Made
- `gencache.rs`: column sets are stored with the chunks (slot top bit set, one per level/x/z). Chunk records are
  unchanged in content. Cache writes run on a `gencache-writer` thread: flush hands over and returns, `sync` waits,
  and drop flushes and joins. The writer also enforces the disk cap, and reports back to the world thread.
  Format 2.
- `gen.rs`: `has_columns`, `insert_columns`. `terrain.rs`: `Column` derives `PartialEq, Debug`.
- `world.rs`: on a cache hit, `preload_columns` puts the stored set in the generator. On a miss, the set is stored
  after the chunk.
- `cachebench.rs`: the cold flush time is now flush plus waiting for the writer; prints column sets read.
- `tests/gencache.rs`: column round trip and preload check (added to the mesh test); `sync` used where a test
  checks the disk size straight after a flush.
- `main.rs` is unchanged; the API used there is the same.
- Merged main after #74 added seven leaf blocks. The block table in `gencache.rs` now lists all 42, and its
  test caught the missing ones, as intended.

## Verified
- `cargo test --release -p terrane_core`: all pass (including the new tests and the block table check).
- `cargo test --release -p orvale`: all pass.
- `cargo fmt --all -- --check` clean; clippy on the changed files: no warnings.
- `cargo build --release -p terrane_app -p orvale_launcher --locked`: builds.
- `cargo run --release -p terrane_core --bin cachebench -- 7` (Linux container, timings noisy between runs):
  ```
  no cache: generate + mesh      2744 chunks   7.042 s
  cold cache: generate, store    2744 chunks   7.328 s, flush and wait for writer 0.019 s
  stored 24.23 MiB, 9258 bytes each
  warm cache #1: read, mesh      2744 chunks   2.803 s  (882 column sets read, 0 generated, 20 region files)
  warm cache #2: read, mesh      2744 chunks   2.693 s
  quads match across all loads: 1042864 total
  ```
  Warm is about 2.6x faster than no cache in the same run. The previous PR's ratio was 2.4x in its run.

## Not verified
- Not run on the PC or a Mac. Nothing seen on screen. The 30 s hitch was not measured in the app; the writer
  removes the disk write from the world thread, but the region serialisation still runs there.
- The ratio barely moved from the previous PR: the remaining warm time is mostly meshing, not columns.

## Next
- Column records compress poorly (about 17 KB raw per set). Plane-split or delta coding would cut the size.
- The warm load is now mostly meshing. A mesh cache needs edit tracking first.
