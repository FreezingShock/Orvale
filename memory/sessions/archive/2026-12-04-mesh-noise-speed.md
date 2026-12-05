# Mesh and noise speed (bit-identical)

Branch `claude/mesh-noise-speed`, from main 4b16575.

## Changed
- `chunk.rs`: `to_dense` walks each packed word once (no division per block). `get` uses shifts, since `64 / bits` is always 1, 2, 4 or 8 bits wide. New test `to_dense_matches_get_at_every_width`.
- `mesh.rs`: `water_quads` checks whether a water cell touches air before computing its corner counts and depths. Interior water cells skip that work. Output order is unchanged.
- `noise.rs`: `value` is `#[inline]`, so fbm's octave loop no longer pays a call per sample.

## Verified
- Output identical to main for seeds 7, 2026 and 1. Digest over every chunk's blocks and every mesh quad, in order (FNV-1a). Same digest file as the earlier corner-cache check.
- `cargo test -p terrane_core`: all pass (122 unit tests plus integration tests). `cargo fmt --check` and clippy clean for the touched files. `cargo check -p terrane_app` builds; one pre-existing warning in `crates/orvale/src/placement.rs` (unused `S_PATCH`), not from this change.
- Timing, `parbench 7 1,4` on a 4-core sandbox, minimum of 3 runs. Base main: 1 thread 2.98 s, 4 threads 0.84 s. Branch: 1 thread 2.73 s, 4 threads 0.82 s. Mesh at 1 thread alone was about 9% faster (1.15 s against 1.27 s) with the chunk and water changes.
- Not verified: the PC's 16 and 22-thread runs, and any visual change (none intended).

## Profile (callgrind, line tables, parbench 7 1)
- `mesh_padded_opts` 33%: spread over the per-voxel passes (three axis passes over all 32768 voxels each). No single hot line. A bitmask face pass is the next step, and it is a larger rewrite.
- `noise::value` 22%: spread over hashing, the floor conversion and the interpolation. Bit-identical micro-changes give small gains. Larger gains need fewer samples, which changes output.

## Not done
- Bitmask face culling for the mesher (needs its own PR and its own digest check).
- Per-column noise sampling. Shape is already sampled per column footprint.
