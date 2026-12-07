# Session: ring reveal fix (2026-12-07)

## Made
- Seed switch worlds build every chunk nearest the camera first, any LOD (`worker::start_world` takes `near_first`;
  `set_seed` passes true, startup passes false). Normal play keeps `lod::load_order`.
- Reveal start is kept per chunk footprint (`pool.reveals`), so remesh and LOD swaps do not replay a settled chunk.
- TERRANE_INPUT `say <line>` step: opens chat, types the line, sends it.

## Verified (and how)
- `cargo test --release -p terrane_core --test load_order`: 7 passed.
- `cargo test --release -p terrane_app --lib pool`: 9 passed.
- `cargo build --release -p terrane_app`: builds on Linux.

## Not verified
- Centre-out arrival on a real GPU (Nate's RTX 3060 Ti). Not seen running on the PC for this commit.
- Frame times with the nearest-first order. The bench has not been rerun.
- Props and water still do not rise with their chunk.

## Next
- Scripted PC run (seed switch, `say /tp` teleports, walk) with before and after shots and frame times.
- Decide whether nearest-first should stay on for the whole switch world or only the first seconds.
