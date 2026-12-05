# 2026-11-30: chunk disk cache (thread "Cache chunks on disk for instant reloads")

## Made
- `crates/terrane_core/src/gencache.rs` (new): the generated-chunk cache. Opens per seed under `cache/gen`, keyed
  by a hash of the generator sources (`SOURCES`). Region files of 8x8x8 chunks per level, rewritten whole on
  flush, 512 MiB cap with oldest-written files removed first, stale generator folders removed on open.
- `crates/terrane_core/src/world.rs`: `World::with_gen_cache`, `World::gen_cache`. `ensure` reads the cache before
  generating and stores what it generates. `flush` also writes the cache, and a failed cache write does not stop
  the save. `Stats.cached` added. Saves still come first.
- `crates/terrane_core/src/lib.rs`: `pub mod gencache;`.
- `crates/terrane_app/src/main.rs`: one line in `worker` that attaches `GenCache::open_default(seed)`, and the import.
- `crates/terrane_core/src/bin/cachebench.rs` (new): cold and warm loads of the view, checks quads match.
- `crates/terrane_core/tests/gencache.rs` (new): 7 tests, including one that fails if a module `gen.rs` reaches is
  missing from `SOURCES` (checked by removing `tree.rs` from the list: it failed).
- `.gitignore`: `/cache/`. `PITFALLS.md`: one entry on the source-hash rule.
- `memory/decisions/2026/2026-11-30-chunk-disk-cache.md`.

## Verified
- `cargo test --release -p terrane_core`: all pass, including the 7 new tests.
- `cargo fmt --all -- --check` clean. `cargo clippy -p terrane_core --release --all-targets`: no warnings in the new or changed files.
- `cargo build --release -p terrane_app -p orvale_launcher --locked`: builds (Linux container, no GPU).
- `cargo run --release -p terrane_core --bin cachebench -- 7`:
  ```
  no cache: generate + mesh              2744 chunks   11.916 s
  cold cache: generate, store, mesh      2744 chunks   13.021 s
  stored 2744 chunks in 3.93 MiB: 1503 bytes each, 21.8x smaller than one byte per block
  warm cache #1: read, mesh              2744 chunks    5.031 s  (20 region files read, 0 generated)
  warm cache #2: read, mesh              2744 chunks    4.949 s
  quads match across all loads: 1049671 total
  ```
  Timings are from this container, which is slower than the PC; the ratio is what matters.

## Not verified
- Not run on the PC or a Mac. No GPU here, so nothing was seen on screen. The app change is one line and only
  attaches the cache; the timing above is the core path, not a full app load.
- The in-app cold and warm loads were not timed. `TERRANE_NO_GEN_CACHE=1` gives the cold comparison on the PC.
- Windows file rename over an existing file was not tested here (`fs::rename` replaces the file on Windows).

## Next
- The warm load still spends about 1.8 s on column heights (`Generator::columns`, used by the water depths, ground
  colour and seabed props), and about 3 s on meshing. Caching column sets is the next small step; a mesh cache needs
  edit tracking first, because a neighbour's edit changes a chunk's mesh.
- Writes happen on the world thread at each flush. If a PC run shows a hitch every 30 s, move the writes to the
  I/O thread that the stress-test thread is building.
