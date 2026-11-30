# Decision: generated chunks are cached on disk, keyed by seed and a hash of the generator

Status: Decided (30 Nov 2026, thread "Cache chunks on disk for instant reloads")

## Decisions
- The cache stores what `Generator::generate` returns: the blocks of an unedited chunk. It does not store meshes. Meshes depend on neighbouring chunks, which player edits change, so a mesh cache needs edit tracking first (Planned, not built).
- Player edits stay in `region.rs` saves and take priority over the cache. The cache never holds an edited chunk (Decided).
- Key: the seed, plus a 64-bit FNV-1a hash of the generator's source files and the cache format (`gencache::SOURCES`, `generator_version`). A folder for any other hash is deleted on open (Decided).
- `SOURCES` lists the modules `gen.rs` reaches through `crate::` paths, plus `region.rs`. `tests/gencache.rs` fails if a reached module is missing. Mesh, world, lod and the renderer are not listed (Decided).
- Storage: one file per 8x8x8 chunks at one level, `cache/gen/v<hash>/seed_<seed>/L<lod>_<rx>_<ry>_<rz>.gen`. Written whole with a temp file and rename. Disk cap 512 MiB across all seeds; the oldest-written files go first (Decided).
- Written on `World::flush` (every 30 s and on quit) and when pending chunks pass 64 MiB. Set `TERRANE_NO_GEN_CACHE=1` to run without it (Decided).
- Colour edits in `block.rs` also change the hash, because colours and block ids share that file. Accepted for now: splitting the colour table out is a later change (Decided).

## Measured (seed 7, the view, `cachebench` in the Linux container; not the PC)
- No cache: 11.9 s. Cold cache: 13.0 s plus 4 ms flush. Warm cache: 5.0 s and 4.9 s, with identical quads.
- Stored: 3.93 MiB for 2,744 chunks, 1,503 bytes each (21.8x smaller than one byte per block).
- A view reads 20 region files.

**Why:** Nathan wants instant reloads and a faster load for areas he has already seen.
**How to apply:** a future cache for meshes or column heights must keep the same key and be checked against edits.
