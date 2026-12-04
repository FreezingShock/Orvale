# Hearthbook hub (central game menu)

- Built the hub from Nathan's approved mockup: centred grid with a big Hearth Level slot, every page built out as
  a grid of icon slots, page header icon with tooltip, skill level tracks, 39 outlined and shaded sprites,
  bordered tooltips that unroll, and a slide between pages. M opens it. Doc: `docs/game/HEARTHBOOK.md`.
- Code: `crates/orvale/src/hub/` (data, sprites, tests) and `crates/terrane_app/src/menu/hub.rs` (drawing).
- Verified: `cargo test -p orvale` passes; capture presets for the hub, all 12 pages, a level track and tooltips,
  on Linux lavapipe (not the PC GPU).
- Not verified: the M key live, animations in motion, real-GPU look. Hub icons are 42 px; long names are tight.
