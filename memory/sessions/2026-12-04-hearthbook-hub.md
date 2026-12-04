# Hearthbook hub (central game menu)

- Added the Hearthbook: `orvale::hub` (tiles, icons, tooltips, page content, Hearth Level, tests) and
  `terrane_app/src/menu/hub.rs` (hub, animated tooltips, one page template). M opens it. `docs/game/HEARTHBOOK.md`.
- Verified: `cargo test -p orvale hub` (3 pass); capture presets on Linux lavapipe (not the PC GPU).
- Not verified: the M key live and the tooltip animation in motion; real-GPU look.
