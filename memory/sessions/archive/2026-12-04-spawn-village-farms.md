# Spawn village: farms, orchard, roads

## Made
- `crates/orvale/src/village.rs`: nine houses (two new), a market, three wheat fields with fence or hedge rings,
  an orchard, a pasture with haystacks, a pond with a stone rim, six gated roads that taper, 13 lantern posts (five new,
  along roads), a chapel spire (HEIGHT 21). The cart is removed (it sat in a field).
- `crates/terrane_core/src/terrain.rs`: `trail_half_width` narrows landmark trails near spawn (engine change, see decision).
- `crates/orvale/tests/village.rs`: the paving test also checks mixed paving cells (a cell with a cobble or marble ground
  layer must come out as a block in that cell). The strict paving-only check stays.
- `crates/terrane_app/src/capture.rs`: presets `village_aerial`, `village_fields`, `village_orchard`.

## Verified
- `cargo test --release -p orvale` (137 pass) and `cargo test --release -p terrane_core` (all suites) on the rebased tree.
- `cargo fmt --all -- --check` clean.
- `cargo clippy --release -p terrane_core --all-targets`: 4 warnings, all in `anim.rs` (pre-existing, not this change).
- Digests, after rebase: seed 7 `ddb5a2bd597be698`, seed 2026 `40d6fda6fac49bb6`, seed 1 `7d8bfd90f83043ec`. Changed (expected: trails and village).
- Captures in capture mode under Xvfb with Mesa lavapipe (software): before and after spawn views, after aerial.
  The aerial shows the new village footprint, the spire, the pond and the orchard block.

## Not verified
- Ground-level views of the orchard trees and the wheat rows did not clearly show in capture mode. The sheet and
  tests confirm the blocks are generated; the renderer's look at ground level is not confirmed. Check on the PC.
- Not seen on the PC's GPU. Software renderer only.
- Bench timings after the change were not re-measured on the rebased tree.
- Windows and macOS not built here; CI is the check.

## Next
- Look at the orchard and wheat from ground level on the PC; add a close preset if the first look is off.
- PR #215 (draft, "Stone disc: wander the cairn's edge") edits the disc in village.rs. Rebase onto it when it merges.
