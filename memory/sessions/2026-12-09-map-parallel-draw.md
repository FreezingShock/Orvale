# Session: map tiles drawn in parallel (9 Dec 2026)

## Made
- `terrane_core::map::raster_many`: draws a list of level-0 map tiles on N threads (std::thread::scope, no new deps).
- `terrane_app` map thread: before the draw slice, `prefetch` draws up to 48 level-0 tiles that the wanted tiles need
  (their level-0 children for coarse tiles) in one parallel round, then `image` combines them as before.
- Toggle: `TERRANE_MAP_THREADS` (default: cores, max 8; `1` = the old one-tile-at-a-time path).
- Refactor: `trim_images` (LRU eviction) shared by `image` and `prefetch`.
- Bench test `crates/terrane_core/tests/map_bench.rs` (ignored): tile draw time, save and load time, and a parity
  check that parallel output equals serial output.

## Verified (and how)
- Cloud box, 4 cores, synthetic store of 144 tiles (`cargo test --release -p terrane_core --test map_bench -- --ignored --nocapture`):
  - one tile: 3.2 to 3.8 ms on one thread.
  - `raster_many`: 1 thread 558 ms, 4 threads 138 ms (4.0x), output identical.
  - save 6 to 9 ms, load 5 to 8 ms for 144 tiles (disk is not the bottleneck).
- `cargo check -p orvale_game` and `-p terrane_app` pass (existing warnings only).
- `tools/quiet.sh test-core` (terrane_core, release) passes, including the boundary guard.

## Not verified
- Real map: no saved world was used, so the real-save load and reopen times are not measured.
- Visual: nothing was run or seen in the game. Headless capture not done in this session.
- PC/GPU: not run. Needs the "Run pending GPU checks on the PC" thread, with `TERRANE_MAP_LOG=1` for
  columns()/save worst and the tile count per round.

## Next
- Bench on a real save: cold open and reopen, with `TERRANE_MAP_THREADS=1` vs default.
- If the PC shows the feed lag still at ~2 s, that is the columns() path on the map thread (not yet split out).
- Disk cache of rendered tile images was not built: the cell store already caches, and a rendered cache would be
  ~256 KB a tile uncompressed (about 700 MB for 2,700 tiles), so it needs compression first.
