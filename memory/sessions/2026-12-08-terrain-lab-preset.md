# Terrain lab capture preset (8 Dec 2026)

## Made
- `TERRANE_TERRAIN_LAB=1` builds the terrain lab: the five terrain blocks as cubes, their bottom slabs and top slabs,
  on a stone platform at 1100, 180, 1100 in a world that never saves (`block_art::terrain_lab_cells`).
- Presets `terrain_lab` (`terrain_lab_front`, `terrain_lab_close`), in `capture.rs`. Documented in `docs/REFERENCE.md`.

## Verified (and how)
- `cargo fmt --all -- --check`: ok. `cargo build --release -p orvale_game`: ok on Linux (after `tools/setup_linux.sh`).
- Headless capture under Xvfb (`TERRANE_TERRAIN_LAB=1 TERRANE_CAPTURE=preset:terrain_lab+d=36+h=13 terrane_app 7`):
  both shots written and looked at. Shots: /mnt/project-files/terrain-lab/. The blocks show their own colours and
  pattern, and the slabs sit in their rows.
- The run then panics with index out of bounds at `capture.rs` `current()` after the last pose. This comes after the
  shots are written. It is not in this change; not fixed here.

## Not verified
- GPU look: pending on Nate's PC after merge.

## Next
- Fix the end-of-capture panic in `capture.rs` (`current()` indexed past the last pose).
