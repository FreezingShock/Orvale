# 2026-12-04 Spectator mode with noclip

## Made
- `GameMode::Spectator` in `crates/orvale/src/mode.rs`: name, blurb, key, the rule methods, `ALL` now has four modes.
- `/gamemode spectator` choice in `crates/orvale/src/commands.rs`.
- `App::apply_mode_body` (`app/switcher.rs`): sets noclip, locks flight on, snaps to first person, closes the Pack.
  Called from `set_mode` and from the capture path in `app/frame.rs`.
- Guards: F and double-tap jump (`app/input.rs`), camera view key R, E and Q, drop pickup (`app/frame.rs`).
- Hidden in Spectator: the hand (`app/character.rs`, `first_person_hand`), the player figure and its shadow blob
  (`character.rs`), the hotbar (`app/chat_keys.rs`).
- Switcher icon: a pale blue-purple cube (`app/switcher.rs`, `icon`).
- Engine: `terrane_core::player::Player::noclip` doc comment updated. No behaviour change in `terrane_core`.
- `terrane_app/src/player.rs`: `set_noclip` and `snap_view` wrappers.
- Capture preset `spectator_inside` (`capture.rs`).
- Docs: `docs/game/GAME.md`, `docs/REFERENCE.md` (presets), `README.md`.

## Verified
- `cargo build --release -p terrane_app`: passes (Linux).
- `cargo test --release -p terrane_core` (134 pass), `--test boundaries` (pass), `cargo test --release -p orvale`
  (135 pass, including a new Spectator rules test and the updated `/gamemode` error text), `-p terrane_app` (95 pass).
- `cargo fmt --all -- --check`: clean.
- Clippy: same 32 warnings on main and on this branch; none in the changed lines.
- Headless capture (Xvfb with Mesa lavapipe software Vulkan, seed 7): `spectator_inside` and `stand_plaza` both
  rendered. The spectator shot has no hand, no figure and no hotbar, and the camera sits inside the ground.
  Seen on lavapipe only, not on the PC's GPU.

## Not verified
- Not seen running on the PC GPU. The `spectator_inside` look (what the underside of the ground looks like from
  inside) has not been judged on real hardware.
- No key presses or G switching were tried: headless capture sends no input. The G switcher's four cards, the
  Spectator icon and the mode toast were not looked at.
- Windows and macOS builds were not run here; CI checks both.
- Walking in Spectator through loaded and unloaded chunks was not tried. Flight reads unloaded chunks as air, as
  Creative already does.

## Next
- PC: run `spectator_inside` from main after merge, then press G to Spectator in play and check the card, the hidden
  hand and hotbar, that F does nothing, and that flying through a hill works.
- A first-person crosshair does not exist in this game (it draws in third person only). Spectator may want one.
