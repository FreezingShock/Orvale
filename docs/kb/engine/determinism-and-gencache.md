# Determinism, digests and the generated-chunk cache

## Purpose

Two promises make the rest of the engine cheap to reason about. First, the same seed and position always give the same
chunk, whatever order chunks are built in. Second, a chunk generated once can be read back from disk on a later visit or
run, and the cache knows when its contents are out of date. This file says how each promise is kept and checked.

## Key files and entry points

- `crates/terrane_core/src/noise.rs`: seeded hashes and noise. Same seed and coordinates, same number on every machine.
- `crates/terrane_core/src/salt.rs`: every sub-seed salt, named and unique. A test (`tests/salt.rs`) checks uniqueness.
- `crates/terrane_core/src/gencache.rs`:
  - `generator_version()`: 64-bit FNV-1a over a format number and the text of every file in `SOURCES`. Changing any
    listed file changes it.
  - `SOURCES`: the list of files that decide a chunk's blocks (`lib.rs`, `block.rs`, `chunk.rs`, `content.rs`, `fine.rs`,
    `gen.rs`, `noise.rs`, `plan.rs`, `terrain.rs`, `landform.rs`, `tree.rs`, `region.rs`, `seabed.rs`, `salt.rs`). A test
    (`tests/gencache.rs`) fails if `gen.rs` depends on a module not listed.
  - `GenCache`: `open(base, seed, spawn_source)`, `open_default`, `get`, `get_columns`, `put`, `put_columns`, `flush`,
    `sync`, `set_disk_cap`. `DISK_CAP` = 512 MiB. `DEFAULT_DIR` = `gen` (under the cache folder).
  - `encode_chunk` (the record codec, which reuses `region::encode`).
- `crates/terrane_core/src/world.rs`: `World::with_gen_cache` attaches the cache. `ensure` reads from it first.
- `crates/orvale_core/src/bin/digest.rs`: the digest tool. Prints one line per seed over the chunks around spawn at three
  levels of detail.

## Data flow

Seed + position -> `Generator::generate` -> chunk. With the cache attached: `GenCache::get` first; on a miss, generate
and `put`, plus `put_columns` for the column set.
A cache directory is keyed by `generator_version`, then by seed (`v<hex version>/seed_<n>/`), then by region key
(`L<lod>_<x>_<y>_<z>.gen`). Changing generation code therefore gives a new directory; old ones are not read.

## Invariants and gotchas

- Generation must not depend on load order. Never read a neighbour, a clock, or a mutable global while generating.
  `tests/load_order.rs` is the guard for this (inferred from its name: it compares output across build orders; read it).
- The cache holds unedited terrain only. Player edits are applied after the cache read (see `saves.md`).
- Changing any listed generation file clears the cache for every seed. Colour edits in `block.rs` also clear it, because
  colours share that file. A cold load then costs about 2.5x a warm one for that run (`docs/pitfalls/worldgen.md`).
- A new module that `gen.rs` reaches must be added to `SOURCES`, or stale chunks are served silently. The guard test is the
  only protection, so run it.
- A failed cache write does not stop a save; it is counted and retried on the next flush (`World::flush`).
- The cache is one writer. Reads that need a lock stay on the world thread.
- `TERRANE_NO_GEN_CACHE` set (any value) turns the app's default cache off (`GenCache::open_default`).
- Digests are not a substitute for the test suite. They show that the world did not change; they do not show the new
  world is right.

## Performance mechanisms and toggles

- Disk cache with a size cap (`DISK_CAP`). Warm loads skip generation and read the column set too (`get_columns`).
- `TERRANE_NO_GEN_CACHE`: run with no cache, to measure generation (used by `cachebench`).
- `cachebench` (`crates/terrane_core/src/bin/cachebench.rs`): cold and warm loads of the view. Fails if warm loads produce
  different quads from cold loads.

## How to test

- `cargo test --release -p terrane_core`: `tests/gencache.rs`, `tests/load_order.rs`, `tests/salt.rs`, `tests/noise.rs`.
- `cargo run --release -p orvale_core --bin digest`: run before and after a change that must not change the world. Equal
  lines mean equal worlds. A difference is either intended (say so in the PR) or a bug.
- `cargo run --release -p terrane_core --bin cachebench -- 7` for cache work.

## Related decisions

- `memory/decisions/2026/2026-11-30-chunk-disk-cache.md`: generated chunks cached on disk, keyed by seed and generator hash.
- `memory/decisions/2026/2026-11-30-column-cache-writer-thread.md`
- `memory/decisions/2026/2026-11-30-named-salts.md`
- `memory/decisions/2026/2026-12-05-digest-baseline-buttons.md`: an example of a digest baseline moving on purpose.
