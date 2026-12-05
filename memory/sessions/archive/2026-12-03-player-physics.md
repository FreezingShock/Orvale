# Walking player: pure physics in terrane_core

## Made
- `crates/terrane_core/src/player.rs`: the body (AABB against blocks, gravity, jump, swim, step up one block,
  fly toggle). It reads blocks through a `Blocks` trait, which `World` implements.
- `lib.rs`: one line, `pub mod player;`.
- `memory/decisions/2026/2026-12-03-player-physics.md`: the constants and what each one means.
- Nothing in `terrane_app`. `main.rs` was not touched, per the instruction to wait for the main.rs split.

## Verified
- `cargo test --release -p terrane_core`: 41 pass, including 15 new player tests. They cover landing on a floor,
  not falling through the world bottom, a wall stop, sliding along a wall, stepping up a one-block ledge and
  refusing a two-block wall, jump height (1.25 within 0.05), a ceiling stopping a jump, water sinking and swimming
  up, gravity returning out of water, fly mode, lifting a body out of rock, determinism, and long frames.
- `cargo clippy --release -p terrane_core`: no warnings in `player.rs`.
- `rustfmt --edition 2021` on `player.rs`. The repo's `cargo fmt --check` already fails in `terrane_app`
  (`main.rs`, `memory.rs`), which this change does not touch.

## Not verified
- Not compiled into the app. No window, no running game, no feel check. The walking and jump numbers are
  guesses from Minecraft; they need a play test.
- Collision reads blocks only. Fine-voxel props (`fine.rs`, `terrane_props`) are not solid for the player.
- Performance: each substep does a handful of block lookups per axis. Not measured.

## Next
- Wire into `terrane_app` once the main.rs split merges: an app-side `Blocks` source (the world thread owns
  `World`, so the lookup needs a plan), spawn at the village plaza feet, a key to toggle fly, walk/fly input
  mapping, and the eye position feeding the camera.
