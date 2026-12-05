# Fix main: edit map types after #283 and #286

## Made
- `live_edits_in` takes `&HashMap<ChunkPos, Arc<Overrides>>` (the edits are `Arc`'d since #286) and maps each entry with `o.as_ref()`.
- The coarse-chunk call site passes `&self.edits`, not `self.edits`.

## Verified
- `origin/main` at e28e40b (#286 squashed on top of #283) did not compile: two E0308 errors in `world.rs`. Its core-tests check failed, and so did lint.
- On this branch: `cargo test --release -p terrane_core` passes (158 lib tests, plus integration tests). `cargo check --release -p terrane_app --no-default-features` passes. `cargo fmt --all -- --check` passes.
- Not verified: the digests (seeds 7, 2026, 1) and the Windows and Mac app builds. CI runs them.

## Not verified
- Clippy's `-1.0 * dash` warning in `anim.rs` is older debt. Lint is informational in CI.

## Next
- The overlap PR (`claude/overlap-prepare-mesh`) rebases onto main once this lands.
