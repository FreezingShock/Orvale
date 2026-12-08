# Capture: current() stays on the last pose (8 Dec 2026)

## Made
- `Capture::current()` clamps to the last pose. It used to index past the end after the final shot, and the app
  exited with status 101 (seen on the terrain lab preset, and in three threads per the coordinator).
- Test `current_stays_on_the_last_pose_after_the_final_shot` in `terrane_app/src/capture.rs`.

## Verified (and how)
- `cargo fmt --all -- --check`: ok. `cargo test --release -p terrane_app capture`: 4 passed.
- Rebuilt `terrane_app` and ran `TERRANE_BLOCK_GALLERY=1 TERRANE_CAPTURE=preset:block_gallery_wide` under Xvfb: shot
  saved, exit 0, no panic.

## Not verified
- The terrain lab preset on this branch: it lives on PR #701, not main, so it was not run here. The panic was seen on it.

## Next
- Once #701 merges, rerun `TERRANE_TERRAIN_LAB=1 ... preset:terrain_lab` and confirm exit 0.
