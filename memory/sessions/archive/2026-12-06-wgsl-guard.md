# Session: boundary guard scans .wgsl

## Made
- `boundaries.rs`: the guard's file scan includes `.wgsl` (same engine crates).
- `KNOWN_BREAKS`: `terrane_app/src/shader.wgsl` as a tolerated break, with a pointer to its decision file.
- Decision: `memory/decisions/2026/2026-12-06-wgsl-guard.md`.

## Verified (and how)
- `cargo test --release -p terrane_core --test boundaries`: pass (2 tests).
- Negative check: with the shader.wgsl line removed, the guard fails on that file; the line restored, it passes.
- `cargo fmt --all -- --check` passes.

## Not verified
- Windows and macOS CI.

## Next
- When the leaves lane edits shader.wgsl, its comments go generic, and the line comes off KNOWN_BREAKS in the same PR (the guard will say so).
