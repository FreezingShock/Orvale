# 2026-12-05: leaf cards, near-camera fix (follow-up to #350)

## Made
- `shader.wgsl`: cards are no longer dropped near the camera. Cube faces (kind 5) still drop inside `CARD_NEAR` (48
  blocks) and cards still drop past it. Within `CARD_CLOSE` (4 blocks) a card gets 45% extra holes, fading to none at
  1 block away. Close cards now read as loose pixels, not hard slabs or cube faces.
- Note: the earlier `leaves_into` render (#350) was taken from a different framing than the preset's current
  position, so the close-up slab note in #350 was about that other framing.

## Verified
- `cargo fmt --all -- --check` passes. `cargo test -p terrane_core --test boundaries` passes.
- `cargo build --release -p orvale_game --locked` builds (Linux).
- Headless captures (xvfb-run, lavapipe, seed 7): all six leaf presets re-rendered. `leaves_under` and `leaves_edge`
  looked at. No hard near slabs in `leaves_under`. `leaves_close` checked for regressions.

## Not verified
- Not seen on a GPU. Frame time and overdraw not measured.
- The `leaves_into` preset (upstream position) frames open terrain, not a canopy, so it does not test near cards.

## Next
- PC GPU check of the six presets before the default changes.
